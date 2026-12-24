use crate::ids::ORIGIN_OF_IRON_MAN;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ForAsLongAs, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Origin of Iron Man: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Tap up to one target creature. It doesn't untap during its controller's untap step for as long as this Saga remains on the battlefield.
// II — Draw two cards.
// III — You may put an artifact card with mana value 5 or less from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_IRON_MAN, "Origin of Iron Man", "{4}{U}")
.with_ability(Ability::chapter(&[1], vec![TargetSpec::creature().optional()], Effect::seq(vec![
    Effect::Tap(Objects::Target(0)),
    // Rule 611.2b: while the Saga remains, whoever controls it.
    Effect::ForAsLongAs {
        condition: ForAsLongAs::SourceRemainsOnBattlefield,
        effect: Box::new(Effect::restrict(Objects::Target(0), Restriction::DoesntUntap)),
    },
])).with_text("I — Tap up to one target creature. It doesn't untap during its controller's untap step for as long as this Saga remains on the battlefield."))
.with_ability(Ability::chapter(&[2], vec![], Effect::draw(2)).with_text("II — Draw two cards."))
.with_ability(Ability::chapter(&[3], vec![], Effect::ChooseCards {
    chooser: PlayerRef::Controller,
    from: CardSource::HandOf(PlayerRef::Controller),
    filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact).max_mana_value(5),
    min: 0,
    max: 1,
    destination: CardDestination::Battlefield,
    rest: RestDestination::Stay,
    together: vec![],
}).with_text("III — You may put an artifact card with mana value 5 or less from your hand onto the battlefield."))
}
