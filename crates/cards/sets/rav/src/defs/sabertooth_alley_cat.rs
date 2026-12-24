use crate::helpers::*;
use crate::ids::SABERTOOTH_ALLEY_CAT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sabertooth Alley Cat: This creature attacks each combat if able.
// {1}{R}: Creatures without defender can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABERTOOTH_ALLEY_CAT,
        "Sabertooth Alley Cat",
        "{1}{R}{R}",
        &["Cat"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            // "Can't be blocked by creatures without defender": the filter is
            // judged as blockers are declared, so later arrivals count too.
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(
                    ObjectFilter::creature().without_keyword(Keyword::Defender),
                ),
            ),
        )
        .with_text("{1}{R}: Creatures without defender can't block this creature this turn."),
    )
}
