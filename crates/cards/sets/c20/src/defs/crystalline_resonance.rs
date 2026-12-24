use crate::helpers::*;
use crate::ids::CRYSTALLINE_RESONANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crystalline Resonance: Whenever you cycle a card, you may have this enchantment become a copy of another target permanent until your next turn, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRYSTALLINE_RESONANCE, "Crystalline Resonance", "{2}{U}").with_ability(
        Ability::triggered(
            you_cycle(),
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Optional {
                // Rules 611.2a / 707.9a.
                effect: Box::new(Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: true,
                }))),
            },
        )
        .with_text("Whenever you cycle a card, you may have this enchantment become a copy of another target permanent until your next turn, except it has this ability."),
    )
}
