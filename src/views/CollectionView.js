/** Base class: subclasses must implement renderItem(model, itemParent). */
export class CollectionView {
  constructor(parent, collection) {
    this.parent = parent;
    this.collection = collection;
  }

  renderItem(model, itemParent) {
    throw new Error(`${this.constructor.name} must implement renderItem()`);
  }

  render() {
    this.parent.innerHTML = '';

    const templateElement = document.createElement('template');

    for (const model of this.collection.models) {
      const itemParent = document.createElement('div');
      this.renderItem(model, itemParent);
      templateElement.content.append(itemParent);
    }

    this.parent.append(templateElement.content);
  }
}
