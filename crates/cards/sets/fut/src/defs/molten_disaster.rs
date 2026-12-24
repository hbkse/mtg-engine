use crate::ids::MOLTEN_DISASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Molten Disaster: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// If this spell was kicked, it has split second. (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Molten Disaster deals X damage to each creature without flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_DISASTER, "Molten Disaster", "{X}{R}{R}")
        .with_ability(Ability::kicker("{R}"))
        // Rules 702.61a / 702.33d: a static ability of the spell, on the
        // stack, while it was kicked.
        .with_ability(Ability::as_long_as(
            Condition::Kicked,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(FilterZone::Stack).this(),
                ability: Box::new(Ability::Keyword(Keyword::SplitSecond)),
            },
        ))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::X,
            },
        )
}
