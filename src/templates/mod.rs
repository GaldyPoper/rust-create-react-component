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

export {{ {0} }};",
        component_name
    )
}

pub fn unit_test_template(component_name: &str) -> String {
    format!(
        "import {{ render, screen }} from '@testing-library/react';
import {{ {0} }} from './{0}';

const tSpy = vi.fn();

vi.mock('next-intl', () => ({{
  useTranslations: (namespace: string) => (key: string) => {{
    tSpy(namespace, key);
    return key;
  }},
}}));

const props = {{}};

describe('{0} unit tests', () => {{
  it('should render', () => {{
    render(
      <{0} {{...props}}>
        <div data-testid=\"child-mock\" />
      </{0} >
    );
    expect(screen.getByTestId('child-mock')).toBeVisible();
  }});
}});",
        component_name
    )
}

pub fn integration_test_template(component_name: &str) -> String {
    format!(
        "import {{ screen }} from '@testing-library/react';
import {{ {0} }} from './{0}';
import {{ renderWithIntl }} from '@shared/utils/test';

describe('{0} unit tests', () => {{
  it('should render', () => {{
    renderWithIntl(
      <{0} data-testid=\"component-mock\" />
    );
    expect(screen.getByTestId('component-mock')).toBeVisible();
  }});
}});",
        component_name
    )
}
