export class Attributes {
  constructor(data) {
    this.data = data;

    // Arrow function keeps `this` bound when `get` is passed around
    this.get = key => {
      return this.data[key];
    };
  }

  set(update) {
    Object.assign(this.data, update);
  }

  getAll() {
    return this.data;
  }
}
