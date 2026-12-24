use crate::ids::LAVA_HOUNDS;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Lava Hounds: Haste
// When this creature enters, it deals 4 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVA_HOUNDS, "Lava Hounds", "{2}{R}{R}", &["Dog"], 4, 4)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::when_enters(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(4),
            })
            .with_text("When this creature enters, it deals 4 damage to you."),
        )
}
