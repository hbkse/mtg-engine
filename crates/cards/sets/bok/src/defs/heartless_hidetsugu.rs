use crate::ids::HEARTLESS_HIDETSUGU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Heartless Hidetsugu: {T}: Heartless Hidetsugu deals damage to each player equal to half that player's life total, rounded down.
pub fn card() -> CardDefinition {
    let half = |of: PlayerRef| Amount::Half {
        of: Box::new(Amount::LifeOf(of)),
        round_up: false,
    };
    CardDefinition::creature(HEARTLESS_HIDETSUGU, "Heartless Hidetsugu", "{3}{R}{R}", &["Ogre", "Shaman"], 4, 3)
.legendary()
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::damage_at_once(Objects::This, vec![(DamageTo::Players(PlayerRef::Controller), half(PlayerRef::Controller)), (DamageTo::Players(PlayerRef::EachOpponent), half(PlayerRef::EachOpponent))])).with_text("{T}: Heartless Hidetsugu deals damage to each player equal to half that player's life total, rounded down."))
}
