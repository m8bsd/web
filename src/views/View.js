/** Base class: subclasses must implement template(). */
export class View {
  constructor(parent, model) {
    this.parent = parent;
    this.model = model;
    this.regions = {};
    this.bindModel();
  }

  template() {
    throw new Error(`${this.constructor.name} must implement template()`);
  }

  regionsMap() {
    return {};
  }

  eventsMap() {
    return {};
  }

  bindModel() {
    this.model.on('change', () => {
      this.render();
    });
  }

  bindEvents(fragment) {
    const eventsMap = this.eventsMap();

    for (const eventKey in eventsMap) {
      const [eventName, selector] = eventKey.split(':');

      fragment.querySelectorAll(selector).forEach(element => {
        element.addEventListener(eventName, eventsMap[eventKey]);
      });
    }
  }

  mapRegions(fragment) {
    const regionsMap = this.regionsMap();

    for (const key in regionsMap) {
      const selector = regionsMap[key];
      const element = fragment.querySelector(selector);

      if (element) {
        this.regions[key] = element;
      }
    }
  }

  onRender() {}

  render() {
    this.parent.innerHTML = '';

    const templateElement = document.createElement('template');
    templateElement.innerHTML = this.template();

    this.bindEvents(templateElement.content);
    this.mapRegions(templateElement.content);

    this.onRender();

    this.parent.append(templateElement.content);
  }
}
