use crate::ids::DANCE_OF_THE_MANSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dance of the Manse: Return up to X target artifact and/or non-Aura enchantment cards each with mana value X or less from your graveyard to the battlefield. If X is 6 or more, those permanents are 4/4 creatures in addition to their other types.
pub fn card() -> CardDefinition {
    let mine = || ObjectFilter::card_in_graveyard().you_control();
    let candidates = ObjectFilter::card_in_graveyard().you_control().any_of(vec![
        mine()
            .with_type(CardType::Artifact)
            .max_mana_value_amount(Amount::X),
        mine()
            .with_type(CardType::Enchantment)
            .not_subtype("Aura")
            .max_mana_value_amount(Amount::X),
    ]);
    CardDefinition::sorcery(DANCE_OF_THE_MANSE, "Dance of the Manse", "{X}{W}{U}").spell(
        vec![TargetSpec::object(candidates).up_to_x()],
        Effect::seq(vec![
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 6,
                },
                // Rules 611.2e / 205.1b: 4/4 creatures in addition to their
                // other types as they enter, with no duration.
                Effect::EntersWith {
                    what: Objects::EachTarget,
                    changes: CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    },
                },
            ),
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
}
