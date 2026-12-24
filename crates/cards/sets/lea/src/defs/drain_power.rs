use crate::ids::DRAIN_POWER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drain Power: Target player activates a mana ability of each land they control. Then that player loses all unspent mana and you add the mana lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAIN_POWER, "Drain Power", "{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ActivateManaAbilityOfEach {
                player: PlayerRef::Target(0),
                what: ObjectFilter::permanent().with_type(CardType::Land),
            },
            Effect::LoseUnspentMana(PlayerRef::Target(0)),
            // Rule 106.13.
            Effect::AddManaLostThisWay,
        ]),
    )
}
