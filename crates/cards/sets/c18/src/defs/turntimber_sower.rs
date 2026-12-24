use crate::helpers::*;
use crate::ids::TURNTIMBER_SOWER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Turntimber Sower: Whenever one or more land cards are put into your graveyard from anywhere, create a 0/1 green Plant creature token.
// {G}, Sacrifice three creatures: Return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TURNTIMBER_SOWER, "Turntimber Sower", "{2}{G}", &["Elf", "Druid"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Any)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Graveyard)
                                .with_type(CardType::Land)
                                .you_own()
                                .token(false),
                        ),
                ),
                vec![],
                Effect::create_tokens(token("c18", token_ids::PLANT_0_1_GREEN), 1),
            )
            .with_text("Whenever one or more land cards are put into your graveyard from anywhere, create a 0/1 green Plant creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{G}, Sacrifice three creatures: Return target land card from your graveyard to your hand."),
        )
}
