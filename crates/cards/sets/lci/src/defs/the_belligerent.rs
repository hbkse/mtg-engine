use crate::helpers::*;
use crate::ids::THE_BELLIGERENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// The Belligerent: Whenever The Belligerent attacks, create a Treasure token. Until end of turn, you may look at the top card of your library any time, and you may play lands and cast spells from the top of your library.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_BELLIGERENT, "The Belligerent", "{2}{U}{R}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
                Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::MayLookAtTopOfLibrary),
                        Ability::Static(StaticAbility::MayPlay {
                            exiled_instead_of_graveyard: false,
                            filter: ObjectFilter::card_in_library()
                                .you_control()
                                .top_of_library(),
                            cast_only: false,
                            free: false,
                            once_per_type: false,
                            condition: None,
                            additional_costs: vec![],
                            life_for_mana_value: false,
                        }),
                    ]),
            ]))
            .with_text("Whenever The Belligerent attacks, create a Treasure token. Until end of turn, you may look at the top card of your library any time, and you may play lands and cast spells from the top of your library."),
        )
        .with_ability(Ability::crew(3))
}
