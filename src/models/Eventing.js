export class Eventing {
  constructor() {
    this.events = {};

    this.on = (eventName, callback) => {
      const handlers = this.events[eventName] || [];
      handlers.push(callback);
      this.events[eventName] = handlers;
    };

    this.trigger = eventName => {
      const handlers = this.events[eventName];

      if (!handlers || handlers.length === 0) {
        return;
      }

      handlers.forEach(callback => {
        callback();
      });
    };
  }
}
