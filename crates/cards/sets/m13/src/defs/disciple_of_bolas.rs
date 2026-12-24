use crate::ids::DISCIPLE_OF_BOLAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Disciple of Bolas: When this creature enters, sacrifice another creature. You gain X life and draw X cards, where X is that creature's power.
pub fn card() -> CardDefinition {
    // "That creature's power": as it last existed (rule 608.2h); 0 when
    // nothing was sacrificed.
    let power = || Amount::Quantity {
        of: Objects::named("sacrificed"),
        what: Quantity::Power,
    };
    CardDefinition::creature(
        DISCIPLE_OF_BOLAS,
        "Disciple of Bolas",
        "{3}{B}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature().other(),
                count: Amount::Fixed(1),
            }.named("sacrificed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: power(),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: power(),
            },
        ]))
        .with_text("When this creature enters, sacrifice another creature. You gain X life and draw X cards, where X is that creature's power."),
    )
}
