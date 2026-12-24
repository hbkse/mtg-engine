use crate::ids::MINDS_DILATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mind's Dilation: Whenever an opponent casts their first spell each turn, that player exiles the top card of their library. If it's a nonland card, you may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MINDS_DILATION, "Mind's Dilation", "{5}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 1),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    })),
                    Effect::CastIfAble {
less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                    },
                ),
            ]),
        )
        .with_text("Whenever an opponent casts their first spell each turn, that player exiles the top card of their library. If it's a nonland card, you may cast it without paying its mana cost."),
    )
}
