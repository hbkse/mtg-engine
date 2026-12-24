use crate::ids::SONG_MAD_TREACHERY_SONG_MAD_RUINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Song-Mad Treachery: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
// // Song-Mad Ruins: This land enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SONG_MAD_TREACHERY_SONG_MAD_RUINS,
        "Song-Mad Treachery",
        "{3}{R}{R}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(SONG_MAD_TREACHERY_SONG_MAD_RUINS, "Song-Mad Ruins")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
