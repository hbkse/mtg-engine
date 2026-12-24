use crate::helpers::*;
use crate::ids::KIMAHRI_VALIANT_GUARDIAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Kimahri, Valiant Guardian: Vigilance
// Ronso Rage — At the beginning of combat on your turn, put a +1/+1 counter on Kimahri and tap target creature an opponent controls. Then you may have Kimahri become a copy of that creature, except its name is Kimahri, Valiant Guardian and it has vigilance and this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIMAHRI_VALIANT_GUARDIAN, "Kimahri, Valiant Guardian", "{2}{G}{U}", &["Cat", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::Tap(Objects::Target(0)),
                    Effect::Optional {
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::Target(0),
                            except: CopyExceptions {
                                name: Some("Kimahri, Valiant Guardian".to_string()),
                                add_abilities: vec![Ability::Keyword(Keyword::Vigilance)],
                                ..Default::default()
                            },
                            keep_this_ability: true,
                            until_end_of_turn: false,
                        }),
                    },
                ]),
            )
            .with_text("Ronso Rage — At the beginning of combat on your turn, put a +1/+1 counter on Kimahri and tap target creature an opponent controls. Then you may have Kimahri become a copy of that creature, except its name is Kimahri, Valiant Guardian and it has vigilance and this ability."),
        )
}
