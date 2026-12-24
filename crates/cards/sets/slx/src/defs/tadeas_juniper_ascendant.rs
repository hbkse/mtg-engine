use crate::helpers::*;
use crate::ids::TADEAS_JUNIPER_ASCENDANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Tadeas, Juniper Ascendant: Reach
// Tadeas has hexproof unless it's attacking.
// Whenever a creature you control with reach attacks, untap it and it can't be blocked by creatures with greater power this combat.
// Whenever one or more creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    let power = |of| {
        Box::new(Amount::Quantity {
            of,
            what: Quantity::Power,
        })
    };
    // The attacker, its power as each block is judged.
    let attacker =
        Objects::Matching(ObjectFilter::creature().with(Predicate::Is(Objects::Triggering)));
    CardDefinition::creature(TADEAS_JUNIPER_ASCENDANT, "Tadeas, Juniper Ascendant", "{2}{G}{W}", &["Human", "Monk"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().attacking(),
            })),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().with_keyword(Keyword::Reach)),
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Triggering),
                    Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                        Objects::Triggering,
                        Restriction::CantBeBlockedBy(
                            ObjectFilter::creature().amount_for_it_at_least(
                                Amount::Minus(power(Objects::Affected), power(attacker)),
                                1,
                            ),
                        ),
                    ))),
                ]),
            )
            .with_text("Whenever a creature you control with reach attacks, untap it and it can't be blocked by creatures with greater power this combat."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control()),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, draw a card."),
        )
}
