use crate::ids::HATEFUL_EIDOLON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Hateful Eidolon: Lifelink
// Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HATEFUL_EIDOLON, "Hateful Eidolon", "{B}", &["Spirit"], 1, 2)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().enchanted(true)),
                vec![],
                // Rules 603.10a / 608.2h: its Auras as it last existed,
                // with their controllers then.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::AttachedWhenItLeft(
                            ObjectFilter::permanent().subtype("Aura").you_control(),
                        ),
                    },
                },
            )
            .with_text("Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached to it."),
        )
}
