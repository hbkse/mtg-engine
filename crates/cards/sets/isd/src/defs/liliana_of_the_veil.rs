use crate::helpers::*;
use crate::ids::LILIANA_OF_THE_VEIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana of the Veil: +1: Each player discards a card.
// −2: Target player sacrifices a creature.
// −6: Separate all permanents target player controls into two piles. That player sacrifices all permanents in the pile of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_OF_THE_VEIL,
        "Liliana of the Veil",
        "{1}{B}{B}",
        "Liliana",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![], discard_for(1, PlayerRef::EachPlayer))
            .with_text("+1: Each player discards a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("−2: Target player sacrifices a creature."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rules 700.3 / 700.3c: Liliana's controller separates the
                // permanents, which stay on the battlefield; that player
                // chooses a pile (608.2d).
                Effect::separate_piles(CardSource::PermanentsOf(PlayerRef::Target(0)), PlayerRef::Target(0), CardDestination::Stay, CardDestination::Stay).named("pile"),
                // Rule 701.21a: that player sacrifices the ones they control.
                Effect::sacrifice_by(Objects::named("pile"), PlayerRef::Target(0)),
            ]),
        )
        .with_text("−6: Separate all permanents target player controls into two piles. That player sacrifices all permanents in the pile of their choice."),
    )
}
