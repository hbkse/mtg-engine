use crate::helpers::*;
use crate::ids::MINA_AND_DENN_WILDBORN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mina and Denn, Wildborn: You may play an additional land on each of your turns.
// {R}{G}, Return a land you control to its owner's hand: Target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINA_AND_DENN_WILDBORN,
        "Mina and Denn, Wildborn",
        "{2}{R}{G}",
        &["Elf", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}{G}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{R}{G}, Return a land you control to its owner's hand: Target creature gains trample until end of turn."),
    )
}
