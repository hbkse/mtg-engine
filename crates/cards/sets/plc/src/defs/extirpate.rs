use crate::ids::EXTIRPATE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Extirpate: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Choose target card in a graveyard other than a basic land card. Search its owner's graveyard, hand, and library for all cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let owner = || PlayerRef::OwnerOfTarget(0);
    CardDefinition::instant(EXTIRPATE, "Extirpate", "{B}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().except(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .supertype(Supertype::Basic)
                        .with_type(CardType::Land),
                ),
            )],
            // Rule 701.23a: every card with that name in the graveyard is
            // exiled; the ones in the hand and library are found only if the
            // searcher wants (ruling), then that player shuffles.
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(owner()),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::HandOf(owner()),
                        CardSource::LibraryOf(owner()),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
}
