use crate::helpers::*;
use crate::ids::RIBBONS_OF_NIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Ribbons of Night: Ribbons of Night deals 4 damage to target creature and you gain 4 life. If {U} was spent to cast this spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIBBONS_OF_NIGHT, "Ribbons of Night", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::gain_life(4),
            Effect::when(spent(ManaType::Blue), Effect::draw(1)),
        ]),
    )
}
