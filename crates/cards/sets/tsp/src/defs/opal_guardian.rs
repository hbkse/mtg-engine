use crate::ids::OPAL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Opal Guardian: When an opponent casts a creature spell, if this permanent is an enchantment, this enchantment becomes a 3/4 Gargoyle creature with flying and protection from red.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_GUARDIAN, "Opal Guardian", "{W}{W}{W}").with_ability(
        // Rule 603.4: an intervening "if"; the change has no duration, and it
        // is no longer an enchantment (205.1a).
        Ability::triggered_if(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_type(CardType::Enchantment),
            },
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(vec![CardType::Creature]),
                    set_subtypes: Some(vec!["Gargoyle".into()]),
                    set_base_pt: Some((3, 4)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Flying),
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                        ),
                    ],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When an opponent casts a creature spell, if this permanent is an enchantment, this enchantment becomes a 3/4 Gargoyle creature with flying and protection from red."),
    )
}
