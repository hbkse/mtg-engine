use crate::ids::TORRENT_OF_SOULS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Torrent of Souls: Return up to one target creature card from your graveyard to the battlefield if {B} was spent to cast this spell. Creatures target player controls get +2/+0 and gain haste until end of turn if {R} was spent to cast this spell. (Do both if {B}{R} was spent.)
pub fn card() -> CardDefinition {
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    let their_creatures = || Objects::Matching(ObjectFilter::creature().controlled_by_target(1));
    CardDefinition::sorcery(TORRENT_OF_SOULS, "Torrent of Souls", "{4}{B/R}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control(),
            )
            .optional(),
            TargetSpec::player(),
        ],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Black),
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
            Effect::when(
                spent(ManaType::Red),
                Effect::seq(vec![
                    Effect::Pump {
                        what: their_creatures(),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(their_creatures(), Keyword::Haste),
                ]),
            ),
        ]),
    )
}
