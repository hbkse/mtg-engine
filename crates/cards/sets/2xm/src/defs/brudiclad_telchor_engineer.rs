use crate::helpers::*;
use crate::ids::BRUDICLAD_TELCHOR_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Brudiclad, Telchor Engineer: Creature tokens you control have haste.
// At the beginning of combat on your turn, create a 2/1 blue Phyrexian Myr artifact creature token. Then you may choose a token you control. If you do, each other token you control becomes a copy of that token.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::permanent().token(true).you_control();
    CardDefinition::creature(BRUDICLAD_TELCHOR_ENGINEER, "Brudiclad, Telchor Engineer", "{4}{U}{R}", &["Phyrexian", "Artificer"], 4, 4)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(Ability::grant(creatures_you_control().token(true), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("c18", token_ids::PHYREXIAN_MYR_2_1_BLUE), 1),
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: tokens(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("chosen"),
                            n: 1,
                        },
                        // With no duration (611.2a).
                        Effect::BecomeCopy {
                            what: Objects::Matching(tokens().other_than(Objects::named("chosen"))),
                            of: Objects::named("chosen"),
                            except: CopyExceptions::default(),
                            keep_this_ability: false,
                            until_end_of_turn: false,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, create a 2/1 blue Phyrexian Myr artifact creature token. Then you may choose a token you control. If you do, each other token you control becomes a copy of that token."),
        )
}
