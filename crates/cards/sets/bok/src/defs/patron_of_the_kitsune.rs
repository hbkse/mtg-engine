use crate::ids::PATRON_OF_THE_KITSUNE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Patron of the Kitsune: Fox offering (You may cast this spell any time you could cast an instant by sacrificing a Fox and paying the difference in mana costs between this and the sacrificed Fox. Mana cost includes color.)
// Whenever a creature attacks, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_KITSUNE,
        "Patron of the Kitsune",
        "{4}{W}{W}",
        &["Spirit"],
        5,
        6,
    )
    .legendary()
    .with_ability(Ability::offering(ObjectFilter::permanent().subtype("Fox")))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a creature attacks, you may gain 1 life."),
    )
}
