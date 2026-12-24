use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

/// Sorcerer (rule 111.10n): a colorless Aura Role enchantment token with
/// enchant creature and "Enchanted creature gets +1/+1 and has 'Whenever
/// this creature attacks, scry 1.'"
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Sorcerer")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(Trigger::this_attacks(), vec![], Effect::scry(1))
                    .with_text("Whenever this creature attacks, scry 1."),
            ),
        }))
}
