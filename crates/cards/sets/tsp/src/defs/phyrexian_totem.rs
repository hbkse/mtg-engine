use crate::helpers::*;
use crate::ids::PHYREXIAN_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Totem: {T}: Add {B}.
// {2}{B}: This artifact becomes a 5/5 black Phyrexian Horror artifact creature with trample until end of turn.
// Whenever this permanent is dealt damage, if it's a creature, sacrifice that many permanents.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_TOTEM, "Phyrexian Totem", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Phyrexian".to_string(), "Horror".to_string()]),
                        set_colors: Some(vec![Color::Black]),
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{2}{B}: This artifact becomes a 5/5 black Phyrexian Horror artifact creature with trample until end of turn."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature(),
                },
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent(),
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever this permanent is dealt damage, if it's a creature, sacrifice that many permanents."),
        )
}
