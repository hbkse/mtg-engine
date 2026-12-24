use crate::ids::FULL_MOONS_RISE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Full Moon's Rise: Werewolf creatures you control get +1/+0 and have trample.
// Sacrifice this enchantment: Regenerate all Werewolf creatures you control.
pub fn card() -> CardDefinition {
    let werewolves = || ObjectFilter::creature().you_control().subtype("Werewolf");
    CardDefinition::enchantment(FULL_MOONS_RISE, "Full Moon's Rise", "{1}{G}")
        .with_ability(Ability::anthem(werewolves(), 1, 0))
        .with_ability(Ability::grant(werewolves(), Keyword::Trample))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::regenerate(Objects::Matching(werewolves())),
            )
            .with_text(
                "Sacrifice this enchantment: Regenerate all Werewolf creatures you control.",
            ),
        )
}
