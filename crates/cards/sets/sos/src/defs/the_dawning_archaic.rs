use crate::helpers::*;
use crate::ids::THE_DAWNING_ARCHAIC;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// The Dawning Archaic: This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// Reach
// Whenever The Dawning Archaic attacks, you may cast target instant or sorcery card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_DAWNING_ARCHAIC, "The Dawning Archaic", "{10}", &["Avatar"], 7, 7)
        .legendary()
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(instant_or_sorcery_in_your_graveyard()),
            condition: None,
        })
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: true,
                    cost: None,
                },
            )
            .with_text("Whenever The Dawning Archaic attacks, you may cast target instant or sorcery card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
        )
}
