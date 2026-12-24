use crate::ids::BROADCAST_TAKEOVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Broadcast Takeover: Gain control of all artifacts your opponents control until end of turn. Untap them. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROADCAST_TAKEOVER, "Broadcast Takeover", "{2}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // "Them": every artifact an opponent controls, pinned before
            // control changes (every candidate is chosen, so no decision).
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .opponent_controls(),
                u32::MAX,
            )
            .named("chosen"),
            Effect::GainControl {
                what: Objects::named("chosen"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::named("chosen")),
            Effect::gain_keyword(Objects::named("chosen"), Keyword::Haste),
        ]),
    )
}
