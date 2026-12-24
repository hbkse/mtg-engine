use crate::helpers::artifact_or_creature;
use crate::ids::GRUBS_COMMAND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grub's Command: Choose two —
// • Create a token that's a copy of target Goblin you control.
// • Creatures target player controls get +1/+1 and gain haste until end of turn.
// • Destroy target artifact or creature.
// • Target player mills five cards, then puts each Goblin card milled this way into their hand.
pub fn card() -> CardDefinition {
    let their_creatures = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    CardDefinition::sorcery(GRUBS_COMMAND, "Grub's Command", "{3}{B}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().subtype("Goblin"),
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
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: their_creatures(),
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(1),
                        },
                        Effect::gain_keyword(their_creatures(), Keyword::Haste),
                    ]),
                ),
                (
                    vec![TargetSpec::object(artifact_or_creature())],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(5),
                        }
                        .named("milled"),
                        Effect::ReturnToHand(Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among(Objects::named("milled"))
                                .subtype("Goblin"),
                        )),
                    ]),
                ),
            ],
        )
}
