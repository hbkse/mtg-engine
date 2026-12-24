use crate::helpers::*;
use crate::ids::NISSA_ASCENDED_ANIMIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nissa, Ascended Animist: Compleated ({G/P} can be paid with {G} or 2 life. For each {G/P} paid with life, this planeswalker enters with two fewer loyalty counters.)
// +1: Create an X/X green Phyrexian Horror creature token, where X is Nissa's loyalty.
// −1: Destroy target artifact or enchantment.
// −7: Until end of turn, creatures you control get +1/+1 for each Forest you control and gain trample.
pub fn card() -> CardDefinition {
    let forests = count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::planeswalker(
        NISSA_ASCENDED_ANIMIST,
        "Nissa, Ascended Animist",
        "{3}{G}{G}{G/P}{G/P}",
        "Nissa",
        7,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rules 606.4 / 608.2h: her loyalty as it resolves, after the
            // +1 was paid.
            Effect::sized_tokens(
                token("one", token_ids::PHYREXIAN_HORROR_X_X_GREEN),
                Amount::Fixed(1),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::Loyalty),
                },
            ),
        )
        .with_text("+1: Create an X/X green Phyrexian Horror creature token, where X is Nissa's loyalty."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−1: Destroy target artifact or enchantment."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: forests.clone(),
                    toughness: forests,
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]),
        )
        .with_text("−7: Until end of turn, creatures you control get +1/+1 for each Forest you control and gain trample."),
    )
}
