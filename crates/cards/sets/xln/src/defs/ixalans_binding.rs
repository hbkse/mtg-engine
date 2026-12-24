use crate::helpers::*;
use crate::ids::IXALANS_BINDING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ixalan's Binding: When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
// Your opponents can't cast spells with the same name as the exiled card.
pub fn card() -> CardDefinition {
    let exiled_with_this = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::enchantment(IXALANS_BINDING, "Ixalan's Binding", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield."),
        )
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares(SharedQuality::Name, exiled_with_this()),
            casters: Who::Opponent,
        }))
}
