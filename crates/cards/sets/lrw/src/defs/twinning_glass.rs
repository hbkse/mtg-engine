use crate::helpers::*;
use crate::ids::TWINNING_GLASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Twinning Glass: {1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same name as a spell that was cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TWINNING_GLASS, "Twinning Glass", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                // Rule 201.2: the same name as a spell cast this turn by
                // anyone, though it has left the stack.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land).shares_with_events(
                        SharedQuality::Name,
                        mtg_engine_core::event::EventFilter::new(
                            mtg_engine_core::event::EventKind::SpellCast,
                        ),
                        mtg_engine_core::event::Window::ThisTurn,
                    ),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 608.2g: one spell, cast as this resolves.
                Effect::CastIfAble {
less: 0,
                    what: Objects::named("taken"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("{1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same name as a spell that was cast this turn."),
    )
}
