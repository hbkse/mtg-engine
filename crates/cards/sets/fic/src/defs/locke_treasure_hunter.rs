use crate::helpers::*;
use crate::ids::LOCKE_TREASURE_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Locke, Treasure Hunter: Locke can't be blocked by creatures with greater power.
// Mug — Whenever Locke attacks, each player mills a card. If a land card was milled this way, create a Treasure token. Until end of turn, you may cast a spell from among those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCKE_TREASURE_HUNTER, "Locke, Treasure Hunter", "{1}{B}{R}", &["Human", "Rogue"], 2, 3)
        .legendary()
        // Rule 608.2h: "greater power" is Locke's power as it's checked.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power_amount(
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    1,
                ),
            )),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    }
                    .named("milled"),
                    // Rule 701.17d: whichever zone it went to.
                    Effect::when(
                        one_exists(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among(Objects::named("milled"))
                                .with_type(CardType::Land),
                        ),
                        Effect::create_tokens(token("fic", token_ids::TREASURE), 1),
                    ),
                    // One spell, whichever card it is (rule 601.3).
                    Effect::MayPlay {
                        what: Objects::named("milled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            up_to: Some(1),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("Mug — Whenever Locke attacks, each player mills a card. If a land card was milled this way, create a Treasure token. Until end of turn, you may cast a spell from among those cards."),
        )
}
