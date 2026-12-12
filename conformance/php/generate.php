<?php

// Runs every case in ../cases through ashallendesign/laravel-config-validator and writes ../fixtures/<group>.json with a
// provenance header.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use AshAllenDesign\ConfigValidator\Exceptions\InvalidConfigValueException;
use AshAllenDesign\ConfigValidator\Providers\ConfigValidatorProvider;
use AshAllenDesign\ConfigValidator\Services\ConfigValidator;
use AshAllenDesign\ConfigValidator\Services\Rule;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Config;
use Illuminate\Support\Facades\Facade;
use Orchestra\Testbench\Concerns\CreatesApplication;

final class ConformanceApp
{
    use CreatesApplication;

    protected function getPackageProviders($app): array
    {
        return [ConfigValidatorProvider::class];
    }

    public function bootApp(string $env, array $configValues): Application
    {
        Facade::clearResolvedInstances();
        $app = $this->createApplication();
        $app['env'] = $env;
        foreach ($configValues as $key => $value) {
            Config::set($key, $value);
        }
        return $app;
    }
}

$runner = new ConformanceApp();

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

foreach (glob($casesDir . '/*.json') ?: [] as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = ['id' => $case['id'], 'out' => dispatch($runner, $case)];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents("$outDir/$group.json", json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
}

/** @param array<string, mixed> $case */
function dispatch(ConformanceApp $runner, array $case): mixed
{
    return match ($case['fn']) {
        'rule_inspect' => handleRuleInspect($case),
        'run_inline' => handleRunInline($runner, $case),
        'command_validate' => handleCommandValidate($runner, $case),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}

/** @param array<string, mixed> $case */
function handleRuleInspect(array $case): array
{
    $rule = Rule::make($case['field']);
    foreach ($case['rule_calls'] ?? [] as $rules) {
        $rule->rules($rules);
    }
    foreach ($case['message_calls'] ?? [] as $messages) {
        $rule->messages($messages);
    }
    foreach ($case['environment_calls'] ?? [] as $envs) {
        $rule->environments($envs);
    }

    return [
        'field_name' => $rule->getFieldName(),
        'rules' => $rule->getRules(),
        'messages' => $rule->getMessages(),
        'environments' => $rule->getEnvironments(),
        'env_constants' => [
            'production' => Rule::ENV_PRODUCTION,
            'local' => Rule::ENV_LOCAL,
            'testing' => Rule::ENV_TESTING,
        ],
    ];
}

/** @param array<string, mixed> $case */
function handleRunInline(ConformanceApp $runner, array $case): array
{
    $env = $case['env'] ?? 'production';
    $config = $case['config'] ?? [];
    $runner->bootApp($env, $config);

    $ruleGroups = [];
    foreach ($case['rule_groups'] as $section => $defs) {
        $sectionRules = [];
        foreach ($defs as $def) {
            $rule = Rule::make($def['field']);
            $rules = [];
            foreach ($def['rules'] ?? [] as $r) {
                if ($r === '__closure_non_empty_upper__') {
                    $rules[] = static function (string $attribute, mixed $value, Closure $fail): void {
                        if (! is_string($value) || $value === '' || $value !== strtoupper($value)) {
                            $fail("The {$attribute} must be a non-empty uppercase string.");
                        }
                    };
                } else {
                    $rules[] = $r;
                }
            }
            $rule->rules($rules);
            if (! empty($def['messages'])) {
                $rule->messages($def['messages']);
            }
            if (! empty($def['environments'])) {
                $rule->environments($def['environments']);
            }
            $sectionRules[] = $rule;
        }
        $ruleGroups[$section] = $sectionRules;
    }

    $validator = new ConfigValidator();
    $throwOnFailure = $case['throw_on_failure'] ?? true;
    $validator->throwExceptionOnFailure($throwOnFailure);

    try {
        $passed = $validator->runInline($ruleGroups);
        $errors = $validator->errors();
        ksort($errors);
        return [
            'passed' => $passed,
            'threw' => false,
            'exception_message' => null,
            'errors' => $errors,
        ];
    } catch (InvalidConfigValueException $e) {
        $errors = $validator->errors();
        ksort($errors);
        return [
            'passed' => false,
            'threw' => true,
            'exception_message' => $e->getMessage(),
            'errors' => $errors,
        ];
    }
}

/** @param array<string, mixed> $case */
function handleCommandValidate(ConformanceApp $runner, array $case): array
{
    $env = $case['env'] ?? 'production';
    $config = $case['config'] ?? [];
    $app = $runner->bootApp($env, $config);

    $tmpDir = sys_get_temp_dir() . '/cv_conformance_' . bin2hex(random_bytes(4));
    mkdir($tmpDir, 0o755, true);

    try {
        foreach ($case['files'] ?? [] as $section => $defs) {
            $lines = ["<?php", "use AshAllenDesign\\ConfigValidator\\Services\\Rule;", "return ["];
            foreach ($defs as $def) {
                $field = var_export($def['field'], true);
                $rules = var_export($def['rules'] ?? [], true);
                $line = "    Rule::make({$field})->rules({$rules})";
                if (! empty($def['messages'])) {
                    $msgs = var_export($def['messages'], true);
                    $line .= "->messages({$msgs})";
                }
                if (! empty($def['environments'])) {
                    $envs = var_export($def['environments'], true);
                    $line .= "->environments({$envs})";
                }
                $lines[] = $line . ",";
            }
            $lines[] = "];";
            file_put_contents($tmpDir . '/' . $section . '.php', implode("\n", $lines) . "\n");
        }

        // Determine relative path from base_path()
        $relPath = str_replace($app->basePath() . '/', '', $tmpDir);
        if ($relPath === $tmpDir) {
            // Symlink inside base_path if outside
            $linkName = 'config-validation-tmp-' . bin2hex(random_bytes(4));
            $linkPath = $app->basePath($linkName);
            symlink($tmpDir, $linkPath);
            $relPath = $linkName;
        }

        $params = ['--path' => $relPath];
        if (! empty($case['filter_files'])) {
            $params['--files'] = $case['filter_files'];
        }

        $exitCode = Artisan::call('config:validate', $params);
        $output = trim(Artisan::output());

        if (isset($linkPath) && is_link($linkPath)) {
            unlink($linkPath);
        }

        return [
            'exit_code' => $exitCode,
            'passed' => $exitCode === 0,
        ];
    } finally {
        foreach (glob($tmpDir . '/*.php') ?: [] as $f) {
            @unlink($f);
        }
        @rmdir($tmpDir);
    }
}
