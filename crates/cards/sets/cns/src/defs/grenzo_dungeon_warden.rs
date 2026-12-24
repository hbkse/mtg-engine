use crate::helpers::*;
use crate::ids::GRENZO_DUNGEON_WARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Grenzo, Dungeon Warden: Grenzo enters with X +1/+1 counters on it.
// {2}: Put the bottom card of your library into your graveyard. If it's a creature card with power less than or equal to Grenzo's power, put it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRENZO_DUNGEON_WARDEN,
        "Grenzo, Dungeon Warden",
        "{X}{B}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(enters_with_plus_one_counters(Amount::X))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::seq(vec![
                Effect::PutIntoGraveyard(Objects::BottomOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("card"),
                // Wherever it went (rule 614.6: a replacement may have exiled it),
                // against Grenzo's power as it last existed (608.2h).
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("card"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .max_power_amount(Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            }),
                    },
                    Effect::put_onto_battlefield(Objects::named("card")),
                ),
            ]),
        )
        .with_text("{2}: Put the bottom card of your library into your graveyard. If it's a creature card with power less than or equal to Grenzo's power, put it onto the battlefield."),
    )
}
