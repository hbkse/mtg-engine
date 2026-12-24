use crate::helpers::*;
use crate::ids::LYDIA_FRYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lydia Frye: Lydia Frye can't be blocked by creatures with power 3 or greater.
// At the beginning of your end step, surveil X, where X is the number of tapped Assassins you control. (Look at the top X cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LYDIA_FRYE, "Lydia Frye", "{2}{U/B}", &["Human", "Assassin"], 3, 2)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::Surveil(count(
                    ObjectFilter::permanent()
                        .subtype("Assassin")
                        .tapped(true)
                        .you_control(),
                )),
            )
            .with_text("At the beginning of your end step, surveil X, where X is the number of tapped Assassins you control."),
        )
}
