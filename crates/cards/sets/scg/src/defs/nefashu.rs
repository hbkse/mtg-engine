use crate::ids::NEFASHU;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nefashu: Whenever this creature attacks, up to five target creatures each get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEFASHU, "Nefashu", "{4}{B}{B}", &["Zombie", "Mutant"], 5, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(5))],
                Effect::pump(Objects::EachTarget, -1, -1),
            )
            .with_text("Whenever this creature attacks, up to five target creatures each get -1/-1 until end of turn."),
        )
}
