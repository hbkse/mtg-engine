use crate::helpers::creatures_you_control;
use crate::ids::DUE_DILIGENCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Due Diligence: Enchant creature
// When this Aura enters, target creature you control other than enchanted creature gets +2/+2 and gains vigilance until end of turn.
// Enchanted creature gets +2/+2 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DUE_DILIGENCE, "Due Diligence", "{2}{W}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().except(ObjectFilter::attached()))],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ]),
            )
            .with_text("When this Aura enters, target creature you control other than enchanted creature gets +2/+2 and gains vigilance until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
