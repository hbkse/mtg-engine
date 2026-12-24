use crate::helpers::*;
use crate::ids::KNOWLEDGE_VAULT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Knowledge Vault: {2}, {T}: Exile the top card of your library face down.
// {0}: Sacrifice this artifact. If you do, discard your hand, then put all cards exiled with this artifact into their owner's hand.
// When this artifact leaves the battlefield, put all cards exiled with it into their owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KNOWLEDGE_VAULT, "Knowledge Vault", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("{2}, {T}: Exile the top card of your library face down."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::seq(vec![
                            Effect::Discard {
                                player: PlayerRef::Controller,
                                count: None,
                            },
                            Effect::ReturnToHand(Objects::ExiledWithThis),
                        ]),
                    ),
                ]),
            )
            .with_text("{0}: Sacrifice this artifact. If you do, discard your hand, then put all cards exiled with this artifact into their owner's hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::PutIntoGraveyard(Objects::ExiledWithThis),
            )
            .with_text("When this artifact leaves the battlefield, put all cards exiled with it into their owner's graveyard."),
        )
}
