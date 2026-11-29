import { renderButton } from '../../../../partials/button/renderButton';

interface ComponentCardFrameProps {
  id: string;
  title: string;
  version?: string;
  badge?: Node | null;
  headerTools?: Node[];
  details: Node[];
  actions: Node[];
}

// Native update cards share layout only; component-specific actions and
// lifecycle state remain owned by their existing controllers.
export function renderComponentCardFrame({
  id,
  title,
  version,
  badge,
  headerTools = [],
  details,
  actions,
}: ComponentCardFrameProps): HTMLElement {
  const main: Node[] = [
    E('b', { class: 'tachyon_updates-page__component__title' }, title),
  ];
  if (badge) main.push(badge);
  if (version !== undefined) {
    main.push(
      E(
        'span',
        {
          class: 'tachyon_updates-page__component__header-version',
          title: version,
        },
        version,
      ),
    );
  }
  const header: Node[] = [
    E('div', { class: 'tachyon_updates-page__component__header-main' }, main),
  ];
  if (headerTools.length > 0) {
    header.push(
      E(
        'div',
        { class: 'tachyon_updates-page__component__header-tools' },
        headerTools,
      ),
    );
  }
  const children: Node[] = [
    E('div', { class: 'tachyon_updates-page__component__header' }, header),
  ];
  if (details.length > 0) {
    children.push(
      E('div', { class: 'tachyon_updates-page__component__details' }, details),
    );
  }
  children.push(
    E('div', { class: 'tachyon_updates-page__component__actions' }, actions),
  );
  return E('div', { id, class: 'tachyon_updates-page__component' }, children);
}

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

// A read-only catalogue supplies an ordinary action row to the same frame.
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
  return renderComponentCardFrame({
    id,
    title,
    version,
    details,
    actions: [
      E(
        'div',
        { class: 'tachyon_updates-page__component__actions-main' },
        [button],
      ),
    ],
  });
}
