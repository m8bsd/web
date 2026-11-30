/**
 * Generic model composed from three collaborators:
 *   attributes: { get(key), set(value), getAll() }
 *   events:     { on(eventName, callback), trigger(eventName) }
 *   sync:       { fetch(id), save(data) }, both returning promises
 */
export class Model {
  constructor(attributes, events, sync) {
    this.attributes = attributes;
    this.events = events;
    this.sync = sync;

    this.on = events.on;
    this.trigger = events.trigger;
    this.get = attributes.get;
  }

  set(update) {
    this.attributes.set(update);
    this.events.trigger('change');
  }

  fetch() {
    const id = this.get('id');

    if (typeof id !== 'number') {
      throw new Error('Cannot fetch without an id');
    }

    this.sync.fetch(id).then(response => {
      this.set(response.data);
    });
  }

  save() {
    this.sync
      .save(this.attributes.getAll())
      .then(() => {
        this.trigger('save');
      })
      .catch(() => {
        this.trigger('error');
      });
  }
}
