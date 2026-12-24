use crate::helpers::*;
use crate::ids::KELLAN_PLANAR_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects, PlayUntil};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Kellan, Planar Trailblazer: {1}{R}: If Kellan is a Scout, it becomes a Human Faerie Detective and gains "Whenever Kellan deals combat damage to a player, exile the top card of your library. You may play that card this turn." {2}{R}: If Kellan is a Detective, it becomes a 3/2 Human Faerie Rogue and gains double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELLAN_PLANAR_TRAILBLAZER,
        "Kellan, Planar Trailblazer",
        "{R}",
        &["Human", "Faerie", "Scout"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::activated(
        vec![mana("{1}{R}")],
        vec![],
        Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).subtype("Scout"),
            },
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Human", "Faerie", "Detective"])),
                    add_abilities: vec![Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        may_play_top(1, None, PlayUntil::EndOfTurn),
                    )],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ),
    ).with_text("{1}{R}: If Kellan is a Scout, it becomes a Human Faerie Detective and gains \"Whenever Kellan deals combat damage to a player, exile the top card of your library. You may play that card this turn.\""))
    .with_ability(Ability::activated(
        vec![mana("{2}{R}")],
        vec![],
        Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                    .subtype("Detective"),
            },
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Human", "Faerie", "Rogue"])),
                    set_base_pt: Some((3, 2)),
                    add_abilities: vec![Ability::Keyword(DoubleStrike)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ),
    ).with_text("{2}{R}: If Kellan is a Detective, it becomes a 3/2 Human Faerie Rogue and gains double strike."))
}
