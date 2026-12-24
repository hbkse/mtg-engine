use crate::helpers::*;
use crate::ids::LIFESPARK_SPELLBOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Lifespark Spellbomb: {G}, Sacrifice this artifact: Until end of turn, target land becomes a 3/3 creature that's still a land.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIFESPARK_SPELLBOMB, "Lifespark Spellbomb", "{1}")
.with_ability(Ability::activated(vec![mana("{G}"), Cost::SacrificeThis], vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )], Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        )).with_text("{G}, Sacrifice this artifact: Until end of turn, target land becomes a 3/3 creature that's still a land."))
.with_ability(
            Ability::activated(vec![mana("{1}"), Cost::SacrificeThis], vec![], Effect::draw(1))
                .with_text("{1}, Sacrifice this artifact: Draw a card."),
        )
}
