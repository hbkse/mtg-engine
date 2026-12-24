use crate::helpers::*;
use crate::ids::THOUSAND_YEAR_ELIXIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thousand-Year Elixir: You may activate abilities of creatures you control as though those creatures had haste.
// {1}, {T}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THOUSAND_YEAR_ELIXIR, "Thousand-Year Elixir", "{3}")
        .with_ability(Ability::Static(StaticAbility::ActivateAsThoughHaste {
            filter: creatures_you_control(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Untap target creature."),
        )
}
