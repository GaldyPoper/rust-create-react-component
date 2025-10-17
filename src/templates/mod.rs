pub fn component_template(component_name: &str) -> String {
    format!(
        "import {{twMerge}} from '@shared/themes';
        import {{type ComponentProps}} from 'react';

        type {0}Props = ComponentProps<'div'>;

        function {0}({{ className, children, ...props }}: {0}Props) {{
          return (
            <div className={{twMerge('', className)}} {{...props}}>
              {{children}}
            </div>
          );
        }}
        
        export {{ {0} }};",  component_name  )
}

pub fn unit_test_template(component_name: &str) -> String {
    format!(
        "import {{ render, screen }} from '@testing-library/react';
import {{ {0} }} from './{0}';

describe('{0} unit tests', () => {{
  it('should render', () => {{
    render(
      <{0} >
        <div data-testid=\"child-mock\" />
      </{0} >
    );
    expect(screen.getByTestId('child-mock')).toBeVisible();
  }});
}});", component_name  )
}