use crate::helpers::*;
use crate::ids::IMPLEMENT_OF_COMBUSTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Implement of Combustion: {R}, Sacrifice this artifact: It deals 1 damage to target player or planeswalker.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENT_OF_COMBUSTION, "Implement of Combustion", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::SacrificeThis],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text(
                "{R}, Sacrifice this artifact: It deals 1 damage to target player or planeswalker.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "When this artifact is put into a graveyard from the battlefield, draw a card.",
            ),
        )
}
