use crate::helpers::*;
use crate::ids::THOUGHT_DISSECTOR;
use mtg_engine_core::Name;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Thought Dissector: {X}, {T}: Target opponent reveals cards from the top of their library until an artifact card or X cards are revealed, whichever comes first. If an artifact card is revealed this way, put it onto the battlefield under your control and sacrifice this artifact. Put the rest of the revealed cards into that player's graveyard.
pub fn card() -> CardDefinition {
    // The artifact card, or the Xth card revealed, stops it.
    let last = ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ObjectFilter::in_zone(FilterZone::Any).amount_for_it_at_least(
            Amount::Minus(
                Box::new(Amount::Quantity {
                    of: Objects::Affected,
                    what: Quantity::CardsAboveItInLibrary,
                }),
                Box::new(Amount::X),
            ),
            -1,
        ),
    ]);
    CardDefinition::artifact(THOUGHT_DISSECTOR, "Thought Dissector", "{4}")
.with_ability(Ability::activated(
    vec![mana("{X}"), Cost::Tap],
    vec![TargetSpec::opponent()],
    Effect::when(
        Condition::AmountAtLeast { amount: Amount::X, n: 1 },
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Target(0),
                filter: last,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            },
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact).among(Objects::Called(Name::ALL_REVEALED)),
            ))
            .named("artifact"),
            Effect::when(
                Condition::AmountAtLeast { amount: Amount::named("artifact"), n: 1 },
                Effect::sacrifice(Objects::This),
            ),
            Effect::PutIntoGraveyard(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Library).among(Objects::Called(Name::ALL_REVEALED)),
            )),
        ]),
    ),
).with_text("{X}, {T}: Target opponent reveals cards from the top of their library until an artifact card or X cards are revealed, whichever comes first. If an artifact card is revealed this way, put it onto the battlefield under your control and sacrifice this artifact. Put the rest of the revealed cards into that player's graveyard."))
}
