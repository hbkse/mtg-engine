use crate::helpers::*;
use crate::ids::KAYLAS_MUSIC_BOX;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kayla's Music Box: {W}, {T}: Look at the top card of your library, then exile it face down. (You may look at it any time.)
// {T}: Until end of turn, you may play cards you own exiled with Kayla's Music Box.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KAYLAS_MUSIC_BOX, "Kayla's Music Box", "{2}")
.legendary()
.with_ability(Ability::activated(
    vec![mana("{W}"), Cost::Tap],
    vec![],
    Effect::seq(vec![
        Effect::LookAt {
            what: Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) },
            player: PlayerRef::Controller,
        },
        Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(1)),
        }).named("exiled"),
        Effect::MayLookWhileExiled { what: Objects::named("exiled"), player: PlayerRef::Controller },
    ]),
).with_text("{W}, {T}: Look at the top card of your library, then exile it face down. (You may look at it any time.)"))
.with_ability(Ability::activated(
    vec![Cost::Tap],
    vec![],
    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_in_exile().you_own().exiled_with_source(),
    ))]),
).with_text("{T}: Until end of turn, you may play cards you own exiled with Kayla's Music Box."))
}
