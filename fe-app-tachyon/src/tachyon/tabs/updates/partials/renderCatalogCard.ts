import { renderButton } from '../../../../partials/button/renderButton';

interface CatalogCardProps {
  id: string;
  title: string;
  version?: string;
  details: Node[];
  actionText: string;
  loading: boolean;
  disabled: boolean;
  onCheck: () => void;
}

export function renderCatalogCard({
  id,
  title,
  version,
  details,
  actionText,
  loading,
  disabled,
  onCheck,
}: CatalogCardProps): HTMLElement {
  const button = renderButton({
    text: actionText,
    loading,
    disabled: loading || disabled,
    onClick: onCheck,
  });
  button.id = `${id}-check`;

  const header = [
    E('b', { class: 'tachyon_updates-page__component__title' }, title),
  ];
  if (version !== undefined) {
    header.push(
      E(
        'span',
        { class: 'tachyon_updates-page__component__header-version' },
        version,
      ),
    );
  }

  return E(
    'div',
    { id, class: 'tachyon_updates-page__component' },
    [
      E('div', { class: 'tachyon_updates-page__component__header-main' }, header),
      E('div', { class: 'tachyon_updates-page__component__details' }, details),
      E('div', { class: 'tachyon_updates-page__component__actions' }, [button]),
    ],
  );
}
