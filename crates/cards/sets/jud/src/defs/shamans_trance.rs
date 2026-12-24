use crate::ids::SHAMANS_TRANCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shaman's Trance: Other players can't play lands or cast spells from their graveyards this turn. You may play lands and cast spells from other players' graveyards this turn as though those cards were in your graveyard.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::instant(SHAMANS_TRANCE, "Shaman's Trance", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GrantPlayerAbilities {
                player: PlayerRef::EachOpponent,
                abilities: vec![
                    Ability::Static(StaticAbility::cant_cast_from_by(Who::You, yours())),
                    Ability::Static(StaticAbility::CantPlayLands {
                        players: Who::You,
                        from: Some(FilterZone::Graveyard),
                        lands: Some(yours()),
                    }),
                ],
                about: None,
            },
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::PlayFromOtherGraveyardsAsYours,
            ),
        ]),
    )
}
