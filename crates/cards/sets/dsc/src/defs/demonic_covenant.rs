use crate::helpers::*;
use crate::ids::DEMONIC_COVENANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Demonic Covenant: Whenever one or more Demons you control attack a player, you draw a card and lose 1 life.
// At the beginning of your end step, create a 5/5 black Demon creature token with flying, then mill two cards. If two cards that share all their card types were milled this way, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    // Rule 701.17d: every card milled, wherever it went.
    let share_all = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("milled")),
            ),
            what: Aggregate::GreatestNumberSharingAllCardTypes,
        },
        n: 2,
    };
    CardDefinition::enchantment(DEMONIC_COVENANT, "Demonic Covenant", "{4}{B}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Demon"])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::permanent()
                            .subtype("Demon")
                            .you_control()
                            .attacking_player(ControllerFilter::Any),
                    ),
                ),
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("Whenever one or more Demons you control attack a player, you draw a card and lose 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("dsc", token_ids::DEMON_5_5_BLACK), 1),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }
                    .named("milled"),
                    Effect::when(share_all, Effect::sacrifice(Objects::This)),
                ]),
            )
            .with_text("At the beginning of your end step, create a 5/5 black Demon creature token with flying, then mill two cards. If two cards that share all their card types were milled this way, sacrifice this enchantment."),
        )
}
