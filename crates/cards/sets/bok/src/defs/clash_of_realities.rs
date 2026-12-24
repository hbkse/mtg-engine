use crate::ids::CLASH_OF_REALITIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Clash of Realities: All Spirits have "When this permanent enters, you may have it deal 3 damage to target non-Spirit creature."
// Non-Spirit creatures have "When this creature enters, you may have it deal 3 damage to target Spirit creature."
pub fn card() -> CardDefinition {
    let enters_damage = |to: ObjectFilter, text: &str| {
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(to)],
            Effect::Optional {
                effect: Box::new(Effect::damage(3, 0)),
            },
        )
        .with_text(text)
    };
    let non_spirit = || ObjectFilter::creature().not_subtype("Spirit");
    CardDefinition::enchantment(CLASH_OF_REALITIES, "Clash of Realities", "{3}{R}")
.with_ability(Ability::Static(StaticAbility::GrantAbility {
    filter: ObjectFilter::permanent().subtype("Spirit"),
    ability: Box::new(enters_damage(non_spirit(), "When this permanent enters, you may have it deal 3 damage to target non-Spirit creature.")),
}))
.with_ability(Ability::Static(StaticAbility::GrantAbility {
    filter: non_spirit(),
    ability: Box::new(enters_damage(ObjectFilter::creature().subtype("Spirit"), "When this creature enters, you may have it deal 3 damage to target Spirit creature.")),
}))
}
