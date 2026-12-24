use crate::helpers::*;
use crate::ids::FINALE_OF_ETERNITY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Finale of Eternity: Destroy up to three target creatures with toughness X or less. If X is 10 or more, return all creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINALE_OF_ETERNITY, "Finale of Eternity", "{X}{B}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().max_toughness_amount(Amount::X))
                .up_to(Amount::Fixed(3)),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 10,
                },
                Effect::put_onto_battlefield(Objects::Matching(creature_card_in_your_graveyard())),
            ),
        ]),
    )
}
