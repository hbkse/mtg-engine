use crate::helpers::*;
use crate::ids::DEADEYE_TRACKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadeye Tracker: {1}{B}, {T}: Exile two target cards from an opponent's graveyard. This creature explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_TRACKER,
        "Deadeye Tracker",
        "{B}",
        &["Human", "Pirate"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()),
                TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls())
                    .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
                Effect::explore(),
            ]),
        )
        .with_text("{1}{B}, {T}: Exile two target cards from an opponent's graveyard. This creature explores."),
    )
}
