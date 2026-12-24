use crate::ids::CLIFFSIDE_RESCUER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cliffside Rescuer: Vigilance
// {T}, Sacrifice this creature: Target permanent you control gains protection from each of your opponents until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything controlled by those players.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLIFFSIDE_RESCUER, "Cliffside Rescuer", "{1}{W}", &["Kor", "Soldier"], 2, 2)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::permanent().you_control()],
            // Rule 702.16k: the opponents are determined as this resolves.
            Effect::gain_protection_from_each_opponent(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Target permanent you control gains protection from each of your opponents until end of turn."),
    )
}
