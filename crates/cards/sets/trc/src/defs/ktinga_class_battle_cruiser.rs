use crate::ids::KTINGA_CLASS_BATTLE_CRUISER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// K't'inga-Class Battle Cruiser: Whenever this Spacecraft enters or attacks, one or two target Klingons and/or Warriors you control gain flying until end of turn.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
// 4+ | Flying
pub fn card() -> CardDefinition {
    let klingon_or_warrior = || {
        TargetSpec::object(
            ObjectFilter::permanent()
                .subtype("Klingon")
                .subtype("Warrior")
                .you_control(),
        )
    };
    CardDefinition::artifact(KTINGA_CLASS_BATTLE_CRUISER, "K't'inga-Class Battle Cruiser", "{3}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![klingon_or_warrior(), klingon_or_warrior().optional()],
                Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
            )
            .with_text("Whenever this Spacecraft enters or attacks, one or two target Klingons and/or Warriors you control gain flying until end of turn."),
        )
        .with_ability(Ability::station())
        .station_symbol(4, vec![Ability::Keyword(Keyword::Flying)], true)
}
