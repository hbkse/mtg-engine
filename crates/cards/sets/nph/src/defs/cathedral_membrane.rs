use crate::ids::CATHEDRAL_MEMBRANE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cathedral Membrane: ({W/P} can be paid with either {W} or 2 life.)
// Defender
// When this creature dies during combat, it deals 6 damage to each creature it blocked this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATHEDRAL_MEMBRANE,
        "Cathedral Membrane",
        "{1}{W/P}",
        &["Phyrexian", "Wall"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::DuringCombat {
                before_blockers: false,
            },
            vec![],
            // Rules 509.1h / 506.4: judged by this combat's blocks, with
            // this creature as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature().blocked_by(ObjectFilter::attached_self()),
                ),
                amount: Amount::Fixed(6),
            },
        )
        .with_text("When this creature dies during combat, it deals 6 damage to each creature it blocked this combat."),
    )
}
