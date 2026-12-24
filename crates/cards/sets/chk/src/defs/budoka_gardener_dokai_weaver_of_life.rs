use crate::helpers::*;
use crate::ids::BUDOKA_GARDENER_DOKAI_WEAVER_OF_LIFE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Budoka Gardener: {T}: You may put a land card from your hand onto the battlefield. If you control ten or more lands, flip this creature.
// // Dokai, Weaver of Life: {4}{G}{G}, {T}: Create an X/X green Elemental creature token, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(BUDOKA_GARDENER_DOKAI_WEAVER_OF_LIFE, "Budoka Gardener", "{1}{G}", &["Human", "Monk"], 2, 1)
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::seq(vec![
    Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().with_type(CardType::Land), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] },
    Effect::when(control_at_least(lands(), 10), Effect::Flip(Objects::This)),
])).with_text("{T}: You may put a land card from your hand onto the battlefield. If you control ten or more lands, flip this creature."))
.flips_into(CardDefinition::creature(BUDOKA_GARDENER_DOKAI_WEAVER_OF_LIFE, "Dokai, Weaver of Life", "", &["Human", "Monk"], 3, 3)
.legendary()
.with_ability(Ability::activated(vec![mana("{4}{G}{G}"), Cost::Tap], vec![], Effect::sized_tokens(token("chk", token_ids::ELEMENTAL_X_X_GREEN), Amount::Fixed(1), count(lands()))).with_text("{4}{G}{G}, {T}: Create an X/X green Elemental creature token, where X is the number of lands you control.")))
}
