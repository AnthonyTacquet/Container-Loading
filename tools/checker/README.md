Example of usage:

```
./checker --instance toy.txt --display --solution solution_toy.txt --no-collision
```

Use the `--help` option to see all available options.

For running it on MacOS, you will need to use the following commands to indicate that the checker is not a malicious software:

```
chmod +x ./checker_macos
xattr -d com.apple.quarantine ./checker_macos
```

