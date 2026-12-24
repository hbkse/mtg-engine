use crate::ids::MEMORIAL_VAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Memorial Vault: {T}, Sacrifice another artifact: Exile the top X cards of your library, where X is one plus the mana value of the sacrificed artifact. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEMORIAL_VAULT, "Memorial Vault", "{3}{R}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                // The sacrificed artifact's mana value as it last existed
                // (rule 608.2h).
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::PaidForCost,
                            what: Quantity::ManaValue,
                        }),
                        1,
                    )),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{T}, Sacrifice another artifact: Exile the top X cards of your library, where X is one plus the mana value of the sacrificed artifact. You may play those cards this turn."),
    )
}
