use crate::helpers::*;
use crate::ids::PETTY_LARCENY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Petty Larceny: Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Look at the top two cards of target opponent's library and exile those cards face down. You may play those cards for as long as they remain exiled, and mana of any type can be spent to cast them. Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PETTY_LARCENY, "Petty Larceny", "{3}{B}")
        .with_ability(Ability::freerunning("{1}{B}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(2)),
                })
                .named("exiled"),
                // Rule 406.3: they were looked at as they were exiled.
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
                Effect::create_tokens(token("acr", token_ids::TREASURE), 1),
            ]),
        )
}
