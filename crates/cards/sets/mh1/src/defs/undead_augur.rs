use crate::helpers::*;
use crate::ids::UNDEAD_AUGUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Undead Augur: Whenever this creature or another Zombie you control dies, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_AUGUR,
        "Undead Augur",
        "{B}{B}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Zombie").you_control(),
            ])),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever this creature or another Zombie you control dies, you draw a card and lose 1 life."),
    )
}
