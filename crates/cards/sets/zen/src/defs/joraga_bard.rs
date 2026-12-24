use crate::helpers::*;
use crate::ids::JORAGA_BARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Joraga Bard: Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JORAGA_BARD, "Joraga Bard", "{3}{G}", &["Elf", "Rogue", "Bard", "Ally"], 1, 4).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_ability(
                    Objects::Matching(ObjectFilter::creature().you_control().subtype("Ally")),
                    Ability::Keyword(Keyword::Vigilance),
                )),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have Ally creatures you control gain vigilance until end of turn."),
    )
}
