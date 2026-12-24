use crate::helpers::*;
use crate::ids::FORIYSIAN_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Foriysian Totem: {T}: Add {R}.
// {4}{R}: This artifact becomes a 4/4 red Giant artifact creature with trample until end of turn.
// As long as this artifact is a creature, it can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FORIYSIAN_TOTEM, "Foriysian Totem", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Giant".to_string()]),
                        set_colors: Some(vec![Color::Red]),
                        set_base_pt: Some((4, 4)),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{4}{R}: This artifact becomes a 4/4 red Giant artifact creature with trample until end of turn."),
        )
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature(),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::BlockAdditional(Amount::Fixed(1)),
            },
        ))
}
