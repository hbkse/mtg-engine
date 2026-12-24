use crate::helpers::*;
use crate::ids::ZENITH_FESTIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};

// Zenith Festival: Exile the top X cards of your library. You may play them until the end of your next turn.
// Harmonize {X}{R}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by an amount of generic mana equal to its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZENITH_FESTIVAL, "Zenith Festival", "{X}{R}{R}")
        .with_ability(Ability::harmonize("{X}{R}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::X),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
}
