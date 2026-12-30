use crate::helpers::*;
use crate::ids::JOLENE_THE_PLUNDER_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Jolene, the Plunder Queen: Whenever a player attacks one or more of your opponents, that attacking player creates a Treasure token.
// If you would create one or more Treasure tokens, instead create those tokens plus an additional Treasure token.
// Sacrifice five Treasures: Put five +1/+1 counters on Jolene.
pub fn card() -> CardDefinition {
    let treasure = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure"));
    CardDefinition::creature(JOLENE_THE_PLUNDER_QUEEN, "Jolene, the Plunder Queen", "{2}{R}{G}", &["Human", "Warrior"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                // Rule 508.3e: attacking a player, not a planeswalker.
                Trigger::AttacksPlayer {
                    attacker: Who::Any,
                    defender: Who::Opponent,
                },
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::ActivePlayer,
                    token("snc", token_ids::TREASURE),
                    Amount::Fixed(1),
                ),
            )
            .with_text("Whenever a player attacks one or more of your opponents, that attacking player creates a Treasure token."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(ObjectFilter::permanent().you_own().subtype("Treasure")),
            },
            instead: Instead::AlsoCreateToken(Box::new(token("snc", token_ids::TREASURE))),
        }))
        .with_ability(
            Ability::activated(
                // Five sacrifices, each a different Treasure.
                vec![treasure(), treasure(), treasure(), treasure(), treasure()],
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 5),
            )
            .with_text("Sacrifice five Treasures: Put five +1/+1 counters on Jolene."),
        )
}
