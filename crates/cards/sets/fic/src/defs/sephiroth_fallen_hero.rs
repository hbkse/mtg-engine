use crate::helpers::*;
use crate::ids::SEPHIROTH_FALLEN_HERO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sephiroth, Fallen Hero: Jenova Cells — Whenever Sephiroth attacks, you may put a cell counter on target creature. Until end of turn, each modified creature you control has base power and toughness 7/5. (Equipment, Auras you control, and counters are modifications.)
// The Reunion — {3}, Sacrifice a modified creature: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    let modified = || creatures_you_control().modified(true);
    CardDefinition::creature(SEPHIROTH_FALLEN_HERO, "Sephiroth, Fallen Hero", "{3}{R}{W}", &["Human", "Avatar", "Soldier"], 7, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Optional {
                        effect: Box::new(put_counters(Objects::Target(0), named("cell"), 1)),
                    },
                    // Rule 611.2c: the creatures modified as it resolves.
                    Effect::set_base_power_toughness(
                        Objects::Matching(modified()),
                        Amount::Fixed(7),
                        Amount::Fixed(5),
                        true,
                    ),
                ]),
            )
            .with_text("Jenova Cells — Whenever Sephiroth attacks, you may put a cell counter on target creature. Until end of turn, each modified creature you control has base power and toughness 7/5."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{3}"), Cost::SacrificeMatching(modified())],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            None,
            "The Reunion — {3}, Sacrifice a modified creature: Return this card from your graveyard to the battlefield tapped.",
        ))
}
