use crate::ids::SPARK_OF_CREATIVITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Spark of Creativity: Choose target creature. Exile the top card of your library. You may have Spark of Creativity deal damage to that creature equal to the exiled card's mana value. If you don't, you may play that card until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPARK_OF_CREATIVITY, "Spark of Creativity", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            // "You may have ... deal damage. If you don't, you may play
            // that card": the choice between the damage and playing it.
            Effect::ChoiceOf(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::ManaValue,
                    },
                }
                .worded("Deal damage to that creature equal to the exiled card's mana value"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                }
                .worded("You may play that card until end of turn"),
            ]),
        ]),
    )
}
