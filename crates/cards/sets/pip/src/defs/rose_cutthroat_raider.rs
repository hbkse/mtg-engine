use crate::helpers::*;
use crate::ids::ROSE_CUTTHROAT_RAIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rose, Cutthroat Raider: First strike
// Raid — At end of combat on your turn, if you attacked this turn, create a Junk token for each opponent you attacked. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
// Whenever you sacrifice a Junk, add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROSE_CUTTHROAT_RAIDER, "Rose, Cutthroat Raider", "{2}{R}{R}", &["Robot"], 3, 2)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::EndOfCombat, Who::You),
                Condition::you_attacked_this_turn(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("pip", token_ids::JUNK),
                    // Rule 508.6: attacking only a planeswalker isn't
                    // attacking the player.
                    Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::attacked(Who::You)
                                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
                        )),
                    },
                ),
            )
            .with_text("Raid — At end of combat on your turn, if you attacked this turn, create a Junk token for each opponent you attacked. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().subtype("Junk").you_control()),
                vec![],
                Effect::add_mana(ManaType::Red),
            )
            .with_text("Whenever you sacrifice a Junk, add {R}."),
        )
}
