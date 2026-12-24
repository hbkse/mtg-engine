use crate::helpers::*;
use crate::ids::THE_DESTINED_WHITE_MAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Destined White Mage: Lifelink
// {W}, {T}: Another target creature you control gains lifelink until end of turn.
// Whenever you gain life, put a +1/+1 counter on target creature you control. If you have a full party, put three +1/+1 counters on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_DESTINED_WHITE_MAGE,
        "The Destined White Mage",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{W}, {T}: Another target creature you control gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::if_else(
                full_party(),
                plus_one(Objects::Target(0), 3),
                plus_one(Objects::Target(0), 1),
            ),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on target creature you control. If you have a full party, put three +1/+1 counters on that creature instead."),
    )
}
