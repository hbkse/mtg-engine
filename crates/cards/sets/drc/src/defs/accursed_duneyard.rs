use crate::helpers::*;
use crate::ids::ACCURSED_DUNEYARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Accursed Duneyard: {T}: Add {C}.
// {2}, {T}: Regenerate target Shade, Skeleton, Specter, Spirit, Vampire, Wraith, or Zombie. (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ACCURSED_DUNEYARD, "Accursed Duneyard")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                // Any permanent of those creature types.
                vec![TargetSpec::object(ObjectFilter::permanent().with(
                    Predicate::Subtype(strings(&[
                        "Shade", "Skeleton", "Specter", "Spirit", "Vampire", "Wraith", "Zombie",
                    ])),
                ))],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Regenerate target Shade, Skeleton, Specter, Spirit, Vampire, Wraith, or Zombie."),
        )
}
