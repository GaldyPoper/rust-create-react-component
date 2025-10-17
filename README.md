# Create Component

A Rust CLI tool that automatically generates React component files with TypeScript and unit tests. This tool helps streamline the development process by creating standardized component templates with proper TypeScript types and testing setup.

## Features

- 🚀 **Fast Component Generation**: Create React components with a single command
- 📝 **TypeScript Support**: Generates components with proper TypeScript types
- 🧪 **Unit Test Templates**: Automatically creates unit test files using React Testing Library
- 🎨 **Styled Components**: Includes `twMerge` for Tailwind CSS class merging
- 📁 **Organized Structure**: Creates a dedicated directory for each component

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- Cargo (comes with Rust)

### Build from Source

1. Clone or download this repository:

   ```bash
   git clone <repository-url>
   cd create-component
   ```

2. Build the project:

   ```bash
   cargo build --release
   ```

3. The executable will be available at `target/release/create-component`

### Optional: Install Globally

To use the tool from anywhere on your system, you can copy the binary to a directory in your PATH:

```bash
# On macOS/Linux
cp target/release/create-component /usr/local/bin/

# Or add to your shell profile for a custom location
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
cp target/release/create-component ~/.cargo/bin/
```

## Usage

### Basic Usage

```bash
create-component <component-name>
```

### Example

```bash
create-component Button
```

This will create a directory structure like this:

```
Button/
├── Button.tsx
└── Button.unit.spec.tsx
```

### Generated Files

#### Component File (`ComponentName.tsx`)

The tool generates a React functional component with:

- TypeScript support with proper prop types
- `twMerge` integration for Tailwind CSS class merging
- Standard React component structure
- Proper export statement

#### Unit Test File (`ComponentName.unit.spec.tsx`)

The tool generates a unit test file with:

- React Testing Library setup
- Basic render test
- Proper import statements
- Jest/Testing Library syntax

## Generated Code Examples

### Component Template

```tsx
import { twMerge } from "@shared/themes";
import { type ComponentProps } from "react";

type ButtonProps = ComponentProps<"div">;

function Button({ className, children, ...props }: ButtonProps) {
  return (
    <div className={twMerge("", className)} {...props}>
      {children}
    </div>
  );
}

export { Button };
```

### Unit Test Template

```tsx
import { render, screen } from "@testing-library/react";
import { Button } from "./Button";

describe("Button unit tests", () => {
  it("should render", () => {
    render(
      <Button>
        <div data-testid="child-mock" />
      </Button>
    );
    expect(screen.getByTestId("child-mock")).toBeVisible();
  });
});
```

## Project Structure

```
create-component/
├── Cargo.toml          # Rust project configuration
├── Cargo.lock          # Dependency lock file
├── LICENSE-MIT         # MIT License
├── LICENSE-APACHE      # Apache License 2.0
├── src/
│   ├── main.rs         # CLI entry point
│   ├── functions/
│   │   └── mod.rs      # File creation logic
│   └── templates/
│       └── mod.rs      # Code templates
└── target/             # Build artifacts
```

## Dependencies

This project has no external dependencies, making it lightweight and fast to compile.

## Development

### Building for Development

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Running the Tool

```bash
cargo run -- <component-name>
```

## Error Handling

The tool includes proper error handling:

- Validates command line arguments
- Handles file system errors gracefully
- Provides clear error messages

## Requirements

- **Rust Edition**: 2024
- **Target**: Any platform supported by Rust
- **Dependencies**: None (pure Rust implementation)

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test your changes
5. Submit a pull request

## License

This project is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be dual licensed as above, without any
additional terms or conditions.

## Troubleshooting

### Common Issues

1. **Permission Denied**: Make sure you have write permissions in the current directory
2. **Component Already Exists**: The tool will overwrite existing files in the component directory
3. **Invalid Component Name**: Use valid identifiers (letters, numbers, underscores, no spaces)

### Getting Help

If you encounter issues:

1. Check that Rust is properly installed
2. Ensure you have write permissions in the target directory
3. Verify the component name is valid (no spaces, special characters)
