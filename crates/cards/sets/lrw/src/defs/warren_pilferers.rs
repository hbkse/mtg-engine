use crate::helpers::*;
use crate::ids::WARREN_PILFERERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warren Pilferers: When this creature enters, return target creature card from your graveyard to your hand. If that card is a Goblin card, this creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_PILFERERS,
        "Warren Pilferers",
        "{4}{B}",
        &["Goblin", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                // Rule 608.2c: judged for the card as it resolves.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("returned"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Goblin"),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::Haste),
                ),
            ]),
        )
        .with_text("When this creature enters, return target creature card from your graveyard to your hand. If that card is a Goblin card, this creature gains haste until end of turn."),
    )
}
