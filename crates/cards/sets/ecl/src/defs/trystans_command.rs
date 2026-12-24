use crate::helpers::*;
use crate::ids::TRYSTANS_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Trystan's Command: Choose two —
// • Create a token that's a copy of target Elf you control.
// • Return one or two target permanent cards from your graveyard to your hand.
// • Destroy target creature or enchantment.
// • Creatures target player controls get +3/+3 until end of turn. Untap them.
pub fn card() -> CardDefinition {
    let permanent_card_in_your_graveyard =
        || TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own());
    let their_creatures = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    // Rule 308.1: a Kindred sorcery with a creature type (308.2).
    CardDefinition::sorcery(TRYSTANS_COMMAND, "Trystan's Command", "{4}{B}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().subtype("Elf"),
                    )],
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
                    },
                ),
                (
                    vec![
                        permanent_card_in_your_graveyard(),
                        permanent_card_in_your_graveyard().optional(),
                    ],
                    Effect::ReturnToHand(Objects::EachTarget),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Creature, CardType::Enchantment]),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: their_creatures(),
                            power: Amount::Fixed(3),
                            toughness: Amount::Fixed(3),
                        },
                        Effect::Untap(their_creatures()),
                    ]),
                ),
            ],
        )
}
