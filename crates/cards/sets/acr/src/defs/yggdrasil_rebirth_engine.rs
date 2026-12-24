use crate::helpers::*;
use crate::ids::YGGDRASIL_REBIRTH_ENGINE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yggdrasil, Rebirth Engine: When Yggdrasil enters, exile all creature cards from your graveyard.
// {T}: Exile the top three cards of your library.
// {4}, {T}: Put a creature card exiled with Yggdrasil onto the battlefield under your control. It gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(YGGDRASIL_REBIRTH_ENGINE, "Yggdrasil, Rebirth Engine", "{3}")
        .legendary()
        // Rules 607.2a, 607.3: both abilities exile cards "with" Yggdrasil.
        .with_ability(
            Ability::when_enters(Effect::ExileWithSource(Objects::Matching(
                creature_card_in_your_graveyard(),
            )))
            .with_text("When Yggdrasil enters, exile all creature cards from your graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                }),
            )
            .with_text("{T}: Exile the top three cards of your library."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    // No target: chosen as it resolves (608.2d).
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                        1,
                    )
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }
                    .named("entered"),
                    Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                ]),
            )
            .with_text("{4}, {T}: Put a creature card exiled with Yggdrasil onto the battlefield under your control. It gains haste until end of turn. Activate only as a sorcery."),
        )
}
