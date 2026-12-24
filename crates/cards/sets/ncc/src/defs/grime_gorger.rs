use crate::helpers::*;
use crate::ids::GRIME_GORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Grime Gorger: Menace
// Whenever this creature attacks, exile up to one card of each card type from defending player's graveyard. Put a +1/+1 counter on this creature for each card exiled this way.
pub fn card() -> CardDefinition {
    // Rule 205.2a: for each card type in turn, up to one card of that type
    // not chosen already, so a card of two types is exiled for either one.
    let card_of = |kind: CardType| {
        ObjectFilter::card_in_graveyard()
            .controlled_by(ControllerFilter::DefendingPlayer)
            .with_type(kind)
    };
    let up_to_one = |kind: CardType, filter: ObjectFilter| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter,
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: true,
        // The words of the choice say which type it is.
        together: vec![Together::EachMatchesADifferent(vec![
            ObjectFilter::in_zone(FilterZone::Any).with_type(kind),
        ])],
    };
    let first = CardType::Artifact;
    let mut steps = vec![up_to_one(first, card_of(first)).named("chosen")];
    for kind in [
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Instant,
        CardType::Kindred,
        CardType::Land,
        CardType::Planeswalker,
        CardType::Sorcery,
    ] {
        let others = card_of(kind).other_than(Objects::named("chosen"));
        steps.push(up_to_one(kind, others).joining("chosen"));
    }
    steps.push(Effect::exile(Objects::named("chosen")).named("exiled"));
    steps.push(Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::named("exiled"),
    });
    CardDefinition::creature(GRIME_GORGER, "Grime Gorger", "{2}{B}{G}", &["Horror"], 3, 3)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::when_attacks(Effect::seq(steps))
                .with_text("Whenever this creature attacks, exile up to one card of each card type from defending player's graveyard. Put a +1/+1 counter on this creature for each card exiled this way."),
        )
}
