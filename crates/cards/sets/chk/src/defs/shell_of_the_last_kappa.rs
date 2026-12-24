use crate::helpers::*;
use crate::ids::SHELL_OF_THE_LAST_KAPPA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shell of the Last Kappa: {3}, {T}: Exile target instant or sorcery spell that targets you. (The spell has no effect.)
// {3}, {T}, Sacrifice Shell of the Last Kappa: You may cast a spell from among cards exiled with Shell of the Last Kappa without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHELL_OF_THE_LAST_KAPPA, "Shell of the Last Kappa", "{3}")
.legendary()
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::object(instant_or_sorcery_spell().targeting_player(ControllerFilter::You))], Effect::ExileWithSource(Objects::Target(0))).with_text("{3}, {T}: Exile target instant or sorcery spell that targets you. (The spell has no effect.)"))
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::cast_any_number(Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()), true).cast_up_to(1)).with_text("{3}, {T}, Sacrifice Shell of the Last Kappa: You may cast a spell from among cards exiled with Shell of the Last Kappa without paying its mana cost."))
}
