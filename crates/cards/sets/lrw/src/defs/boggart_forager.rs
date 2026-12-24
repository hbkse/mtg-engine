use crate::helpers::*;
use crate::ids::BOGGART_FORAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boggart Forager: {R}, Sacrifice this creature: Target player shuffles their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_FORAGER,
        "Boggart Forager",
        "{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::Shuffle {
                player: PlayerRef::Target(0),
            },
        )
        .with_text("{R}, Sacrifice this creature: Target player shuffles their library."),
    )
}
