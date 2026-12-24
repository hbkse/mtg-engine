use crate::ids::CREEPY_DOLL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Creepy Doll: Indestructible
// Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CREEPY_DOLL, "Creepy Doll", "{5}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::flip_coin(Some(Effect::Destroy(Objects::Triggering)), None),
            )
            .with_text("Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip, destroy that creature."),
        )
}
