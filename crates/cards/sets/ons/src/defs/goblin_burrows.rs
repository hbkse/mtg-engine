use crate::helpers::*;
use crate::ids::GOBLIN_BURROWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Goblin Burrows: {T}: Add {C}.
// {1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(GOBLIN_BURROWS, "Goblin Burrows")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::object(creatures_of_type("Goblin"))],
                Effect::pump(0, 2, 0),
            )
            .with_text("{1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn."),
        )
}
