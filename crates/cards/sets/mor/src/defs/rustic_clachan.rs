use crate::ids::RUSTIC_CLACHAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rustic Clachan: As this land enters, you may reveal a Kithkin card from your hand. If you don't, this land enters tapped.
// {T}: Add {W}.
// Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::land(RUSTIC_CLACHAN, "Rustic Clachan")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Kithkin"),
            ),
        ))
        .with_ability(Ability::tap_for_mana(
            mtg_engine_core::mana::ManaType::White,
        ))
        .with_ability(Ability::reinforce(Amount::Fixed(1), "{1}{W}"))
}
