use crate::helpers::*;
use crate::ids::GATE_TO_THE_AFTERLIFE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gate to the Afterlife: Whenever a nontoken creature you control dies, you gain 1 life. Then you may draw a card. If you do, discard a card.
// {2}, {T}, Sacrifice this artifact: Search your graveyard, hand, and/or library for a card named God-Pharaoh's Gift and put it onto the battlefield. If you search your library this way, shuffle. Activate only if there are six or more creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GATE_TO_THE_AFTERLIFE, "Gate to the Afterlife", "{3}")
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().token(false).you_control()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), may_draw_then_discard()]),
        )
        .with_text("Whenever a nontoken creature you control dies, you gain 1 life. Then you may draw a card. If you do, discard a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 6,
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_and_or(
                    vec![CardSource::Graveyard, CardSource::HandOf(PlayerRef::Controller), CardSource::Library],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).named("God-Pharaoh's Gift"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                ),
            )
        })
        .with_text("{2}, {T}, Sacrifice this artifact: Search your graveyard, hand, and/or library for a card named God-Pharaoh's Gift and put it onto the battlefield. If you search your library this way, shuffle. Activate only if there are six or more creature cards in your graveyard."),
    )
}
