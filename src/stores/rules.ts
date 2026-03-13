import { defineStore } from "pinia";
import { ref } from "vue";
import { api, type Rule } from "../api/tauri";

export const useRulesStore = defineStore("rules", () => {
  const rules = ref<Rule[]>([]);

  async function load() {
    const config = await api.getConfig();
    rules.value = config.rules;
  }

  async function addRule(rule: Omit<Rule, "id">) {
    const newRule: Rule = {
      ...rule,
      id: crypto.randomUUID(),
    };
    rules.value.push(newRule);
    await api.saveRules(rules.value);
  }

  async function deleteRule(ruleId: string) {
    rules.value = rules.value.filter((r) => r.id !== ruleId);
    await api.saveRules(rules.value);
  }

  async function moveRule(fromIndex: number, toIndex: number) {
    const [removed] = rules.value.splice(fromIndex, 1);
    rules.value.splice(toIndex, 0, removed);
    await api.saveRules(rules.value);
  }

  return { rules, load, addRule, deleteRule, moveRule };
});
