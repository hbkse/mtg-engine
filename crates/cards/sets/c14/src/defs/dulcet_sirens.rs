use crate::helpers::*;
use crate::ids::DULCET_SIRENS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dulcet Sirens: {U}, {T}: Target creature attacks target opponent this turn if able.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DULCET_SIRENS, "Dulcet Sirens", "{2}{U}", &["Siren"], 1, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![TargetSpec::creature(), TargetSpec::opponent()],
                // Rule 508.1d: one requirement, obeyed only by attacking that
                // player. Ruling: nothing if either target is illegal.
                Effect::when(
                    Condition::SamePlayer(PlayerRef::Target(1), PlayerRef::EachOpponent),
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::AttacksPlayerIfAble(Who::Opponent),
                    ),
                ),
            )
            .with_text("{U}, {T}: Target creature attacks target opponent this turn if able."),
        )
        .with_ability(Ability::morph("{U}"))
}
