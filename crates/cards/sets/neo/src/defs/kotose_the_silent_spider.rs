use crate::ids::KOTOSE_THE_SILENT_SPIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kotose, the Silent Spider: When Kotose enters, exile target card other than a basic land card from an opponent's graveyard. Search that player's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles. For as long as you control Kotose, you may play one of the exiled cards, and you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    let owner = PlayerRef::OwnerOfTarget(0);
    CardDefinition::creature(
        KOTOSE_THE_SILENT_SPIDER,
        "Kotose, the Silent Spider",
        "{3}{U}{B}",
        &["Human", "Ninja"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .opponent_controls()
                    .except(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic),
                    ),
            )],
            Effect::seq(vec![
                // The target is exiled whatever is found (rule 608.2c);
                // the search then finds any number of the same name (by
                // the target as it last existed, 608.2h).
                Effect::ExileWithSource(Objects::Target(0)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(owner),
                        CardSource::HandOf(owner),
                        CardSource::LibraryOf(owner),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
                // Rules 611.2b, 609.4b.
                Effect::MayPlay {
                    what: Objects::ExiledWithThis,
                    choose: None,
                    until: PlayUntil::WhileYouControlSource,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        up_to: Some(1),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When Kotose enters, exile target card other than a basic land card from an opponent's graveyard. Search that player's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles. For as long as you control Kotose, you may play one of the exiled cards, and you may spend mana as though it were mana of any color to cast it."),
    )
}
