use crate::helpers::*;
use crate::ids::MYTH_REALIZED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Myth Realized: Whenever you cast a noncreature spell, put a lore counter on this enchantment.
// {2}{W}: Put a lore counter on this enchantment.
// {W}: Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its other types and gains "This creature's power and toughness are each equal to the number of lore counters on it."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYTH_REALIZED, "Myth Realized", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                put_counters(Objects::This, named("lore"), 1),
            )
            .with_text("Whenever you cast a noncreature spell, put a lore counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}")],
                vec![],
                put_counters(Objects::This, named("lore"), 1),
            )
            .with_text("{2}{W}: Put a lore counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Monk".into(), "Avatar".into()],
                        base_pt_from_counters: Some(named("lore")),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{W}: Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its other types and gains \"This creature's power and toughness are each equal to the number of lore counters on it.\""),
        )
}
