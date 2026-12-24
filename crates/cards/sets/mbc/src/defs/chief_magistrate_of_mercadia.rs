use crate::helpers::*;
use crate::ids::CHIEF_MAGISTRATE_OF_MERCADIA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Chief Magistrate of Mercadia: When Chief Magistrate of Mercadia enters, you become the monarch.
// At the beginning of your upkeep, create a 2/1 red Goblin creature token with haste. Then if you're the monarch, for each creature token you control, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHIEF_MAGISTRATE_OF_MERCADIA, "Chief Magistrate of Mercadia", "{4}{R}{W}", &["Human", "Noble"], 3, 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When Chief Magistrate of Mercadia enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("rvr", token_ids::GOBLIN_2_1_RED_HASTE), 1),
                    Effect::when(
                        Condition::you_are_the_monarch(),
                        Effect::CreateTokenCopies {
                            tapped: false,
                            attached_to: None,
                            of: Objects::Matching(creatures_you_control().token(true)),
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: Default::default(),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, create a 2/1 red Goblin creature token with haste. Then if you're the monarch, for each creature token you control, create a token that's a copy of it."),
        )
}
