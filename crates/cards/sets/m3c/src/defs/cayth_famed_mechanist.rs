use crate::helpers::*;
use crate::ids::CAYTH_FAMED_MECHANIST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cayth, Famed Mechanist: Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
// Other nontoken creatures you control have fabricate 1.
// {2}, {T}: Choose one —
// • Populate.
// • Proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAYTH_FAMED_MECHANIST,
        "Cayth, Famed Mechanist",
        "{1}{U}{R}{W}",
        &["Dwarf", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::fabricate(1))
    .with_ability(have(
        creatures_you_control().other().token(false),
        Ability::fabricate(1),
    ))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::populate()),
                SpellMode::new(vec![], Effect::Proliferate),
            ],
            ..ActivatedAbility::new(vec![mana("{2}"), Cost::Tap], vec![], Effect::seq(vec![]))
        })
        .with_text("{2}, {T}: Choose one —"),
    )
}
