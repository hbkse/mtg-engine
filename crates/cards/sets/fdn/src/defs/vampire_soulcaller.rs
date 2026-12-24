use crate::ids::VAMPIRE_SOULCALLER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vampire Soulcaller: Flying. This creature can't block. When this creature enters, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_SOULCALLER,
        "Vampire Soulcaller",
        "{4}{B}",
        &["Vampire", "Warlock"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(Creature)
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    ).with_text("When this creature enters, return target creature card from your graveyard to your hand."))
}
