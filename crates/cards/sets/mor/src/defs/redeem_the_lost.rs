use crate::ids::REDEEM_THE_LOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Redeem the Lost: Target creature you control gains protection from the color of your choice until end of turn. Clash with an opponent. If you win, return Redeem the Lost to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDEEM_THE_LOST, "Redeem the Lost", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rules 608.2d / 611.2c: the chosen color is fixed into the
            // granted protection (702.16a).
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
            Effect::clash(),
            // Rule 608.2n: with a won clash the spell goes to its owner's
            // hand as it resolves, never to the graveyard.
            Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
        ]),
    )
}
