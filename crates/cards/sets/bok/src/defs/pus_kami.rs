use crate::helpers::*;
use crate::ids::PUS_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Pus Kami: {B}, Sacrifice this creature: Destroy target nonblack creature.
// Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PUS_KAMI, "Pus Kami", "{5}{B}{B}", &["Spirit"], 3, 3)
        .with_ability(Ability::soulshift(6))
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_color(Color::Black),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{B}, Sacrifice this creature: Destroy target nonblack creature."),
        )
}
