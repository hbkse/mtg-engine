use crate::helpers::*;
use crate::ids::COILING_REBIRTH;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coiling Rebirth: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Return target creature card from your graveyard to the battlefield. Then if the gift was promised and that creature isn't legendary, create a token that's a copy of that creature, except it's 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COILING_REBIRTH, "Coiling Rebirth", "{3}{B}{B}")
        .gift(Gift::Card)
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                Effect::when(
                    Condition::All(vec![
                        Condition::GiftPromised,
                        Condition::Not(Box::new(Condition::Matches {
                            what: Objects::named("entered"),
                            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
                        })),
                    ]),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("entered"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        tapped: false,
                        except: CopyExceptions {
                            power_toughness: Some((1, 1)),
                            ..Default::default()
                        },
                    },
                ),
            ]),
        )
}
