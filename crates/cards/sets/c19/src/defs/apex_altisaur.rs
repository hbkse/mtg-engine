use crate::helpers::opponents_creature;
use crate::ids::APEX_ALTISAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Apex Altisaur: When this creature enters, it fights up to one target creature you don't control.
// Enrage — Whenever this creature is dealt damage, it fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    let fight = || {
        (
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
    };
    let (enters, enters_fight) = fight();
    let (enrage, enrage_fight) = fight();
    CardDefinition::creature(APEX_ALTISAUR, "Apex Altisaur", "{7}{G}{G}", &["Dinosaur"], 10, 10)
        .with_ability(
            Ability::triggered(Trigger::this_enters(), enters, enters_fight).with_text(
                "When this creature enters, it fights up to one target creature you don't control.",
            ),
        )
        .with_ability(
            // Enrage is an ability word (rule 207.2c).
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                enrage,
                enrage_fight,
            )
            .with_text("Enrage — Whenever this creature is dealt damage, it fights up to one target creature you don't control."),
        )
}
