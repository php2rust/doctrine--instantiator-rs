<?php
// Records what Doctrine\Instantiator\Instantiator does with class names for
// the Rust port: tests/data/instantiator.json.
//
//   scripts/record.sh
//
// Each name is instantiated twice by one Instantiator, so the second call
// takes the cached factory or prototype. A result is the object's class and
// public properties, or the exception, its message, code and previous one.

declare(strict_types=1);

namespace App {
    class Plain
    {
        public string $name = 'anonymous';
        /** @var list<int> */
        public array $list = [1, 2];

        public function __construct()
        {
            throw new \LogicException('The constructor is not called');
        }
    }

    final class FinalPlain
    {
        public ?string $name = null;
    }

    class UncloneablePlain
    {
        public int $clones = 0;

        private function __clone()
        {
        }
    }

    abstract class AbstractPlain
    {
    }

    interface PlainInterface
    {
    }

    trait PlainTrait
    {
    }

    enum PlainEnum
    {
        case One;
    }

    // Final with an internal ancestor: the un-serialization path.
    final class FinalInternalChild extends \ArrayObject
    {
    }

    // __wakeup() runs for these: ArrayObject would run its __unserialize().
    final class ThrowsException extends \Exception
    {
        public function __wakeup(): void
        {
            throw new \DomainException('no wakeup', 7);
        }
    }

    final class ThrowsError extends \Exception
    {
        public function __wakeup(): void
        {
            throw new \Error('an error', 8);
        }
    }

    final class ThrowsLater extends \Exception
    {
        public static int $calls = 0;

        public function __wakeup(): void
        {
            if (++self::$calls > 1) {
                throw new \DomainException('the second time', 9);
            }
        }
    }

    final class RaisesNotice extends \Exception
    {
        public function __wakeup(): void
        {
            trigger_error('a notice', E_USER_NOTICE);
        }
    }
}

namespace {
    use Doctrine\Instantiator\Instantiator;

    error_reporting(E_ALL & ~E_DEPRECATED);

    $src = dirname(__DIR__, 2) . '/upstream/doctrine/instantiator/src/Doctrine/Instantiator/';
    require $src . 'InstantiatorInterface.php';
    require $src . 'Exception/ExceptionInterface.php';
    require $src . 'Exception/InvalidArgumentException.php';
    require $src . 'Exception/UnexpectedValueException.php';
    require $src . 'Instantiator.php';

    $thrown = static fn (?Throwable $e): ?array => $e === null ? null : [
        'class' => $e::class,
        // The file and line of the un-serialization, as in the port's tests
        'message' => preg_replace('/in file "[^"]+" at line "\d+"/', 'in file "FILE" at line "LINE"', $e->getMessage()),
        'code' => $e->getCode(),
    ];

    $names = [
        'App\Plain', 'app\PLAIN', '\App\Plain', 'App\FinalPlain', 'App\UncloneablePlain',
        'App\AbstractPlain', 'app\abstractplain', '\App\AbstractPlain',
        'App\PlainInterface', 'app\plaininterface', '\App\PlainInterface',
        'App\PlainTrait', 'app\plaintrait',
        'App\PlainEnum', 'app\plainenum', '\App\PlainEnum',
        'App\Missing', '\App\Missing', '', ' App\Plain', 'App\Plain ', '\\\\App\Plain',
        'App\FinalInternalChild',
        'App\ThrowsException', 'App\ThrowsError', 'App\ThrowsLater', 'App\RaisesNotice',
    ];

    $cases = [];
    foreach ($names as $name) {
        $results = [];
        $objects = [];
        for ($i = 0; $i < 2; $i++) {
            try {
                $objects[] = $object = (new Instantiator())->instantiate($name);
                $results[] = ['object' => $object::class, 'properties' => (object) get_object_vars($object)];
            } catch (Throwable $e) {
                $results[] = ['thrown' => $thrown($e), 'previous' => $thrown($e->getPrevious())];
            }
        }
        $cases[] = [
            'name' => $name,
            'results' => $results,
            'same' => count($objects) === 2 ? $objects[0] === $objects[1] : null,
        ];
    }

    echo json_encode(['php' => PHP_VERSION, 'cases' => $cases], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT), "\n";
}
