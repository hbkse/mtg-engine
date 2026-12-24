use crate::helpers::*;
use crate::ids::SEASCAPE_AERIALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seascape Aerialist: Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEASCAPE_AERIALIST, "Seascape Aerialist", "{4}{U}", &["Merfolk", "Wizard", "Ally"], 2, 3).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_ability(
                    Objects::Matching(ObjectFilter::creature().you_control().subtype("Ally")),
                    Ability::Keyword(Keyword::Flying),
                )),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain flying until end of turn."),
    )
}
