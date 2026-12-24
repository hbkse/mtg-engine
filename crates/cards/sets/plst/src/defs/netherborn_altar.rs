use crate::helpers::*;
use crate::ids::NETHERBORN_ALTAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Netherborn Altar: {T}, Put a soul counter on this artifact: Put your commander into your hand from the command zone. Then you lose 3 life for each soul counter on this artifact.
pub fn card() -> CardDefinition {
    let soul = || named("soul");
    CardDefinition::artifact(NETHERBORN_ALTAR, "Netherborn Altar", "{1}{B}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::PutCounter {
                    counter: soul(),
                    count: 1,
                },
            ],
            vec![],
            Effect::seq(vec![
                // Rule 903.3: of two commanders, one of your choice (the
                // ruling); outside a Commander game there is none.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::in_zone(FilterZone::Command)
                        .commander()
                        .you_own(),
                    1,
                )
                .named("commander"),
                Effect::ReturnToHand(Objects::named("commander")),
                // Rule 608.2h: as many as it had, if it has left.
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Product(
                        Box::new(Amount::Fixed(3)),
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(soul()),
                        }),
                    ),
                },
            ]),
        )
        .with_text("{T}, Put a soul counter on this artifact: Put your commander into your hand from the command zone. Then you lose 3 life for each soul counter on this artifact."),
    )
}
