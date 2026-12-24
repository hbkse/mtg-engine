use crate::helpers::*;
use crate::ids::ON_THIN_ICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// On Thin Ice: Enchant snow land you control
// When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ON_THIN_ICE,
        "On Thin Ice",
        "{W}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Snow)
            .you_control(),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            // Rule 610.3: until this Aura leaves the battlefield.
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::This,
            },
        )
        .with_text("When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield."),
    )
}
