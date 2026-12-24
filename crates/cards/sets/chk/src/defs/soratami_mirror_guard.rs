use crate::helpers::*;
use crate::ids::SORATAMI_MIRROR_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soratami Mirror-Guard: Flying
// {2}, Return a land you control to its owner's hand: Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SORATAMI_MIRROR_GUARD, "Soratami Mirror-Guard", "{3}{U}", &["Moonfolk", "Wizard"], 3, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![
                mana("{2}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ], vec![TargetSpec::object(ObjectFilter::creature().max_power(2))], Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked)).with_text("{2}, Return a land you control to its owner's hand: Target creature with power 2 or less can't be blocked this turn."))
}
