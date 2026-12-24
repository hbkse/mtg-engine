use crate::helpers::*;
use crate::ids::KILLER_SERVICE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Killer Service: When this enchantment enters, create a number of Food tokens equal to the number of opponents you have. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// At the beginning of your end step, you may pay {2} and sacrifice a token. If you do, create a 4/4 green Rhino Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KILLER_SERVICE, "Killer Service", "{2}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ncc", token_ids::FOOD),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::All(vec![])),
                },
            ))
            .with_text("When this enchantment enters, create a number of Food tokens equal to the number of opponents you have."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAndSacrifice {
                        mana: cost("{2}"),
                        filter: ObjectFilter::permanent().token(true).you_control(),
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("snc", token_ids::RHINO_WARRIOR),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, you may pay {2} and sacrifice a token. If you do, create a 4/4 green Rhino Warrior creature token."),
        )
}
