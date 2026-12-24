use crate::ids::DEEM_WORTHY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deem Worthy: Deem Worthy deals 7 damage to target creature.
// Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)
// When you cycle this card, you may have it deal 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEEM_WORTHY, "Deem Worthy", "{4}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(7, 0))
        .with_ability(Ability::cycling("{3}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::damage(2, 0)),
                },
            )
            .with_text(
                "When you cycle this card, you may have it deal 2 damage to target creature.",
            ),
        )
}
