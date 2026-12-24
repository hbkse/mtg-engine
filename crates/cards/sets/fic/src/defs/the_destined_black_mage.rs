use crate::helpers::*;
use crate::ids::THE_DESTINED_BLACK_MAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Destined Black Mage: Deathtouch
// {B}, {T}: Another target creature you control gains deathtouch until end of turn.
// Whenever you cast a noncreature spell, The Destined Black Mage deals 1 damage to each opponent. If you have a full party, it deals 3 damage to each opponent instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_DESTINED_BLACK_MAGE, "The Destined Black Mage", "{2}{B}", &["Human", "Wizard"], 3, 2)
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("{B}, {T}: Another target creature you control gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            // Rule 700.8c.
            Effect::If {
                condition: full_party(),
                then: Box::new(damage_each_opponent(3)),
                otherwise: Some(Box::new(damage_each_opponent(1))),
            },
        )
        .with_text("Whenever you cast a noncreature spell, The Destined Black Mage deals 1 damage to each opponent. If you have a full party, it deals 3 damage to each opponent instead."),
    )
}
