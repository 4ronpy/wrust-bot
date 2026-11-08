--
-- PostgreSQL database dump
--

\restrict 15V0JeCPOrfZmSeYu1RInL40bb0j0Ob3Ps3P6dunp7GIYgzhm8IrwzkNQRhhf4W

-- Dumped from database version 17.10
-- Dumped by pg_dump version 18.6

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: _heroku; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA _heroku;


--
-- Name: public; Type: SCHEMA; Schema: -; Owner: -
--

-- *not* creating schema, since initdb creates it


--
-- Name: pg_stat_statements; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS pg_stat_statements WITH SCHEMA public;


--
-- Name: create_ext(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.create_ext() RETURNS event_trigger
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

DECLARE

  schemaname pg_catalog.TEXT;
  databaseowner pg_catalog.TEXT;

  r pg_catalog.RECORD;

BEGIN
  IF tg_tag OPERATOR(pg_catalog.=) 'CREATE EXTENSION'
       OR tg_tag OPERATOR(pg_catalog.=) 'ALTER EXTENSION' THEN
    PERFORM _heroku.validate_search_path();

    FOR r IN SELECT * FROM pg_catalog.pg_event_trigger_ddl_commands()
    LOOP
        CONTINUE WHEN (r.command_tag OPERATOR(pg_catalog.!=) 'CREATE EXTENSION'
                         AND r.command_tag OPERATOR(pg_catalog.!=) 'ALTER EXTENSION')
                      OR r.object_type OPERATOR(pg_catalog.!=) 'extension';

        schemaname := (
            SELECT n.nspname
            FROM pg_catalog.pg_extension AS e
            INNER JOIN pg_catalog.pg_namespace AS n
            ON e.extnamespace OPERATOR(pg_catalog.=) n.oid
            WHERE e.oid OPERATOR(pg_catalog.=) r.objid
        );

        databaseowner := (
            SELECT pg_catalog.pg_get_userbyid(d.datdba)
            FROM pg_catalog.pg_database d
            WHERE d.datname OPERATOR(pg_catalog.=) pg_catalog.current_database()
        );
        --RAISE NOTICE 'Record for event trigger %, objid: %,tag: %, current_user: %, schema: %, database_owenr: %', r.object_identity, r.objid, tg_tag, current_user, schemaname, databaseowner;
        -- Though not ideal, we do not fully quality operators; we should be protected by validate_search_path
        IF r.object_identity OPERATOR(pg_catalog.=) 'address_standardizer_data_us' THEN
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'us_gaz');
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'us_lex');
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'us_rules');
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'amcheck' THEN
            -- Grant execute permissions on amcheck functions (bt_*, gin_*, and verify_*)
            PERFORM _heroku.grant_function_execute_for_extension(r.objid, schemaname, databaseowner, ARRAY['bt_%', 'gin_%', 'verify_%'], NULL);
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'dblink' THEN
            -- Grant execute permissions on dblink functions, excluding dblink_connect_u()
            -- which allows unauthenticated connections and should remain superuser-only
            PERFORM _heroku.grant_function_execute_for_extension(r.objid, schemaname, databaseowner, ARRAY['dblink%'], 'dblink_connect_u%');
            -- Explicitly revoke permissions on dblink_connect_u functions as a safety measure
            -- in case they were granted by default or in a previous version
            BEGIN
                EXECUTE pg_catalog.format('REVOKE EXECUTE ON FUNCTION %I.dblink_connect_u(text) FROM %I;', schemaname, databaseowner);
            EXCEPTION WHEN OTHERS THEN
                -- Function might not exist, continue
                NULL;
            END;
            BEGIN
                EXECUTE pg_catalog.format('REVOKE EXECUTE ON FUNCTION %I.dblink_connect_u(text, text) FROM %I;', schemaname, databaseowner);
            EXCEPTION WHEN OTHERS THEN
                -- Function might not exist, continue
                NULL;
            END;
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'dict_int' THEN
            EXECUTE pg_catalog.format('ALTER TEXT SEARCH DICTIONARY %I.intdict OWNER TO %I;', schemaname, databaseowner);
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'pg_prewarm' THEN
            -- Grant execute permissions on pg_prewarm and autoprewarm functions
            PERFORM _heroku.grant_function_execute_for_extension(
                r.objid, schemaname, databaseowner, ARRAY['pg_prewarm%', 'autoprewarm%'], NULL
            );
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'pg_partman' THEN
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'part_config');
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'part_config_sub');
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT, UPDATE, INSERT, DELETE', databaseowner, 'custom_time_partitions');
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'pg_stat_statements' THEN
            PERFORM _heroku.grant_function_execute_for_extension(
                r.objid, schemaname, databaseowner, ARRAY['pg_stat_statements%'], 'pg_stat_statements_reset%'
            );
            EXECUTE pg_catalog.format(
                'GRANT EXECUTE ON FUNCTION %I.pg_stat_statements_reset TO %I',
                schemaname, pg_catalog.current_user()
            );
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'postgres_fdw' THEN
            -- Grant USAGE on the foreign data wrapper (required for creating foreign servers and user mappings)
            EXECUTE pg_catalog.format('GRANT USAGE ON FOREIGN DATA WRAPPER postgres_fdw TO %I;', databaseowner);
            -- Grant execute permissions on all postgres_fdw functions
            PERFORM _heroku.grant_function_execute_for_extension(r.objid, schemaname, databaseowner, ARRAY['postgres_fdw%'], NULL);
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'postgis' THEN
            PERFORM _heroku.postgis_after_create();
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'postgis_raster' THEN
            PERFORM _heroku.postgis_after_create();
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT', databaseowner, 'raster_columns');
            PERFORM _heroku.grant_table_if_exists(schemaname, 'SELECT', databaseowner, 'raster_overviews');
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'postgis_topology' THEN
            PERFORM _heroku.postgis_after_create();
            EXECUTE pg_catalog.format('ALTER SCHEMA topology OWNER TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT USAGE ON SCHEMA topology TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA topology TO %I;', databaseowner);
            PERFORM _heroku.grant_table_if_exists('topology', 'SELECT, UPDATE, INSERT, DELETE', databaseowner);
            EXECUTE pg_catalog.format('GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA topology TO %I;', databaseowner);
        ELSIF r.object_identity OPERATOR(pg_catalog.=) 'postgis_tiger_geocoder' THEN
            PERFORM _heroku.postgis_after_create();
            EXECUTE pg_catalog.format('ALTER SCHEMA tiger OWNER TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT USAGE ON SCHEMA tiger TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA tiger TO %I;', databaseowner);
            PERFORM _heroku.grant_table_if_exists('tiger', 'SELECT, UPDATE, INSERT, DELETE', databaseowner);
            EXECUTE pg_catalog.format('ALTER SCHEMA tiger_data OWNER TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT USAGE ON SCHEMA tiger_data TO %I;', databaseowner);
            EXECUTE pg_catalog.format('GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA tiger_data TO %I;', databaseowner);
            PERFORM _heroku.grant_table_if_exists('tiger_data', 'SELECT, UPDATE, INSERT, DELETE', databaseowner);
        END IF;
    END LOOP;
  END IF;
END;
$$;


--
-- Name: drop_ext(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.drop_ext() RETURNS event_trigger
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

DECLARE

  schemaname pg_catalog.TEXT;
  databaseowner pg_catalog.TEXT;

  r pg_catalog.RECORD;

BEGIN
  IF tg_tag OPERATOR(pg_catalog.=) 'DROP EXTENSION' THEN
    PERFORM _heroku.validate_search_path();

    FOR r IN SELECT * FROM pg_catalog.pg_event_trigger_dropped_objects()
    LOOP
      CONTINUE WHEN r.object_type OPERATOR(pg_catalog.!=) 'extension';

      databaseowner := (
            SELECT pg_catalog.pg_get_userbyid(d.datdba)
            FROM pg_catalog.pg_database d
            WHERE d.datname OPERATOR(pg_catalog.=) pg_catalog.current_database()
      );

      --RAISE NOTICE 'Record for event trigger %, objid: %,tag: %, current_user: %, database_owner: %, schemaname: %', r.object_identity, r.objid, tg_tag, current_user, databaseowner, r.schema_name;

      IF r.object_identity OPERATOR(pg_catalog.=) 'postgis_topology' THEN
          EXECUTE pg_catalog.format('DROP SCHEMA IF EXISTS topology');
      END IF;
    END LOOP;

  END IF;
END;
$$;


--
-- Name: extension_before_drop(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.extension_before_drop() RETURNS event_trigger
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

DECLARE

  query pg_catalog.TEXT;

BEGIN
  -- skip this validation if executed by an rds_superuser
  IF tg_tag OPERATOR(pg_catalog.=) 'DROP EXTENSION' AND NOT pg_catalog.pg_has_role(session_user, 'rds_superuser', 'MEMBER') THEN
    PERFORM _heroku.validate_search_path();

    query := pg_catalog.unistr(pg_catalog.lower(pg_catalog.current_query()));
    IF query OPERATOR(pg_catalog.~) '\mplpgsql\M' THEN
      RAISE EXCEPTION 'The plpgsql extension is required for database management and cannot be dropped.';
    END IF;
  END IF;
END;
$$;


--
-- Name: extension_before_run(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.extension_before_run() RETURNS event_trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
  IF tg_tag OPERATOR(pg_catalog.=) 'CREATE EXTENSION'
       OR tg_tag OPERATOR(pg_catalog.=) 'ALTER EXTENSION'
       OR tg_tag OPERATOR(pg_catalog.=) 'DROP EXTENSION' THEN
    PERFORM _heroku.validate_search_path();
    PERFORM _heroku.validate_pg_temp_clean();
    PERFORM _heroku.validate_extension_query();
    -- DROP runs no install script, so the reset value can't be applied mid-command.
    IF tg_tag OPERATOR(pg_catalog.!=) 'DROP EXTENSION' THEN
      PERFORM _heroku.validate_reset_search_path();
    END IF;
  END IF;
END;
$$;


--
-- Name: grant_function_execute_for_extension(oid, text, text, text[], text); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.grant_function_execute_for_extension(extension_oid oid, schemaname text, databaseowner text, name_patterns text[] DEFAULT NULL::text[], exclude_pattern text DEFAULT NULL::text) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

DECLARE
    func_rec pg_catalog.RECORD;

BEGIN
    PERFORM _heroku.validate_search_path();

    -- Dynamically grant execute permissions on extension functions.
    -- Finds functions belonging to the extension via pg_depend and grants execute permissions.
    FOR func_rec IN
        SELECT p.oid::regprocedure::text as func_sig
        FROM pg_catalog.pg_depend d
        JOIN pg_catalog.pg_proc p ON d.objid OPERATOR(pg_catalog.=) p.oid
        JOIN pg_catalog.pg_namespace n ON p.pronamespace OPERATOR(pg_catalog.=) n.oid
        WHERE d.refclassid OPERATOR(pg_catalog.=) 'pg_catalog.pg_extension'::regclass::oid
          AND d.refobjid OPERATOR(pg_catalog.=) extension_oid
          AND d.deptype OPERATOR(pg_catalog.=) 'e'
          AND n.nspname OPERATOR(pg_catalog.=) schemaname::name
          AND (name_patterns IS NULL OR p.proname OPERATOR(pg_catalog.~~) ANY(name_patterns))
          AND (exclude_pattern IS NULL OR p.proname OPERATOR(pg_catalog.!~~) exclude_pattern)
    LOOP
        BEGIN
            EXECUTE pg_catalog.format('GRANT EXECUTE ON FUNCTION %s TO %I;', func_rec.func_sig, databaseowner);
        EXCEPTION WHEN OTHERS THEN
            -- Function might not exist or already granted, continue
            NULL;
        END;
    END LOOP;
END;
$$;


--
-- Name: grant_table_if_exists(text, text, text, text); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.grant_table_if_exists(alias_schemaname text, grants text, databaseowner text, alias_tablename text DEFAULT NULL::text) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

BEGIN
  PERFORM _heroku.validate_search_path();

  IF alias_tablename IS NULL THEN
    EXECUTE pg_catalog.format('GRANT %s ON ALL TABLES IN SCHEMA %I TO %I;', grants, alias_schemaname, databaseowner);
  ELSE
    IF EXISTS (SELECT 1 FROM pg_catalog.pg_tables WHERE pg_tables.schemaname OPERATOR(pg_catalog.=) alias_schemaname::name AND pg_tables.tablename OPERATOR(pg_catalog.=) alias_tablename::name) THEN
      EXECUTE pg_catalog.format('GRANT %s ON TABLE %I.%I TO %I;', grants, alias_schemaname, alias_tablename, databaseowner);
    END IF;
  END IF;
END;
$$;


--
-- Name: pg_stat_statements_reset(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.pg_stat_statements_reset() RETURNS timestamp with time zone
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $_$
DECLARE
  v_extversion pg_catalog.text;
  v_schema     pg_catalog.text;
  v_arg_types  pg_catalog.text;
  v_rettype    pg_catalog.regtype;
  v_target_oid pg_catalog.oid;
  v_rows       pg_catalog.int8;
  v_result     pg_catalog.timestamptz;
BEGIN
  SELECT e.extversion INTO v_extversion
  FROM pg_catalog.pg_extension e
  WHERE e.extname OPERATOR(pg_catalog.=) 'pg_stat_statements';

  IF NOT FOUND THEN
    RAISE EXCEPTION 'pg_stat_statements is not installed';
  END IF;

  SELECT n.nspname,
         pg_catalog.oidvectortypes(p.proargtypes),
         p.prorettype,
         p.oid
    INTO v_schema, v_arg_types, v_rettype, v_target_oid
  FROM pg_catalog.pg_depend d
  JOIN pg_catalog.pg_extension pe ON pe.oid OPERATOR(pg_catalog.=) d.refobjid
    AND d.refclassid OPERATOR(pg_catalog.=) 'pg_catalog.pg_extension'::regclass::oid
  JOIN pg_catalog.pg_proc p ON p.oid OPERATOR(pg_catalog.=) d.objid
    AND d.classid OPERATOR(pg_catalog.=) 'pg_catalog.pg_proc'::regclass::oid
  JOIN pg_catalog.pg_namespace n ON n.oid OPERATOR(pg_catalog.=) p.pronamespace
  WHERE pe.extname OPERATOR(pg_catalog.=) 'pg_stat_statements'
    AND d.deptype OPERATOR(pg_catalog.=) 'e'
    AND p.proname OPERATOR(pg_catalog.=) 'pg_stat_statements_reset'
    AND p.prokind OPERATOR(pg_catalog.=) 'f';

  IF NOT FOUND THEN
    RAISE EXCEPTION 'pg_stat_statements_reset is not a member of the pg_stat_statements extension'
      USING HINT = 'Reinstall pg_stat_statements by running "DROP EXTENSION pg_stat_statements; CREATE EXTENSION pg_stat_statements;".';
  END IF;

  -- Each branch below is keyed to a signature we have verified against a real
  -- pg_stat_statements release. To support a new signature, add a branch; do
  -- not loosen an existing match. v_arg_types is a canonical type-name list
  -- such as 'oid, oid, bigint' -- never parameter names.

  -- pg_stat_statements 1.7-1.10: pg_stat_statements_reset(oid, oid, bigint) -> void
  IF v_arg_types OPERATOR(pg_catalog.=) 'oid, oid, bigint'
     AND v_rettype OPERATOR(pg_catalog.=) 'pg_catalog.void'::pg_catalog.regtype THEN
    EXECUTE pg_catalog.format(
      'SELECT %1$I.pg_stat_statements_reset($1, $2, $3) WHERE pg_catalog.to_regprocedure(%2$L)::pg_catalog.oid OPERATOR(pg_catalog.=) $4',
      v_schema,
      pg_catalog.format('%I.pg_stat_statements_reset(oid, oid, bigint)', v_schema)
    )
    USING 0::pg_catalog.oid,
          (SELECT oid FROM pg_catalog.pg_database WHERE datname OPERATOR(pg_catalog.=) pg_catalog.current_database()),
          0::pg_catalog.int8,
          v_target_oid;

    GET DIAGNOSTICS v_rows = ROW_COUNT;
    IF v_rows OPERATOR(pg_catalog.=) 0 THEN
      RAISE EXCEPTION 'pg_stat_statements_reset resolution changed mid-call; refusing to invoke a non-member function';
    END IF;

    -- This ABI returns void, so synthesize the reset time for our callers.
    v_result := pg_catalog.clock_timestamp();

  -- pg_stat_statements 1.11, 1.12: pg_stat_statements_reset(oid, oid, bigint, boolean) -> timestamptz
  ELSIF v_arg_types OPERATOR(pg_catalog.=) 'oid, oid, bigint, boolean'
     AND v_rettype OPERATOR(pg_catalog.=) 'pg_catalog.timestamptz'::pg_catalog.regtype THEN
    EXECUTE pg_catalog.format(
      'SELECT %1$I.pg_stat_statements_reset($1, $2, $3, $4) WHERE pg_catalog.to_regprocedure(%2$L)::pg_catalog.oid OPERATOR(pg_catalog.=) $5',
      v_schema,
      pg_catalog.format('%I.pg_stat_statements_reset(oid, oid, bigint, boolean)', v_schema)
    )
    USING 0::pg_catalog.oid,
          (SELECT oid FROM pg_catalog.pg_database WHERE datname OPERATOR(pg_catalog.=) pg_catalog.current_database()),
          0::pg_catalog.int8,
          false,
          v_target_oid
    INTO v_result;

    GET DIAGNOSTICS v_rows = ROW_COUNT;
    IF v_rows OPERATOR(pg_catalog.=) 0 THEN
      RAISE EXCEPTION 'pg_stat_statements_reset resolution changed mid-call; refusing to invoke a non-member function';
    END IF;

  -- pg_stat_statements 1.6 and older ship only a 0-argument reset() that cannot
  -- scope to the current database. Bail with a clear, version-specific message.
  ELSIF v_arg_types OPERATOR(pg_catalog.=) '' THEN
    RAISE EXCEPTION 'Heroku does not support pg_stat_statements_reset(%) in pg_stat_statements version %',
      v_arg_types, v_extversion
      USING HINT = 'Upgrade to a supported version with "ALTER EXTENSION pg_stat_statements UPDATE;"';

  ELSE
    RAISE EXCEPTION 'Heroku does not support pg_stat_statements_reset(%) returning % in pg_stat_statements version %',
      v_arg_types, v_rettype::pg_catalog.text, v_extversion
      USING HINT = 'Upgrade to a supported version with "ALTER EXTENSION pg_stat_statements UPDATE;"';
  END IF;

  RETURN v_result;
END;
$_$;


--
-- Name: postgis_after_create(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.postgis_after_create() RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$
DECLARE
    schemaname pg_catalog.TEXT;
    databaseowner pg_catalog.TEXT;
BEGIN
    PERFORM _heroku.validate_search_path();
    PERFORM _heroku.validate_reset_search_path();

    schemaname := (
        SELECT n.nspname
        FROM pg_catalog.pg_extension AS e
        INNER JOIN pg_catalog.pg_namespace AS n ON e.extnamespace OPERATOR(pg_catalog.=) n.oid
        WHERE e.extname OPERATOR(pg_catalog.=) 'postgis'
    );
    databaseowner := (
        SELECT pg_catalog.pg_get_userbyid(d.datdba)
        FROM pg_catalog.pg_database d
        WHERE d.datname OPERATOR(pg_catalog.=) pg_catalog.current_database()
    );

    EXECUTE pg_catalog.format('GRANT EXECUTE ON FUNCTION %I.st_tileenvelope TO %I;', schemaname, databaseowner);
    EXECUTE pg_catalog.format('GRANT SELECT, UPDATE, INSERT, DELETE ON TABLE %I.spatial_ref_sys TO %I;', schemaname, databaseowner);
END;
$$;


--
-- Name: sanitize_search_path(text); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.sanitize_search_path(unsafe_search_path text DEFAULT NULL::text) RETURNS text
    LANGUAGE plpgsql
    AS $$
DECLARE
  search_path_parts pg_catalog.TEXT[];
  safe_search_path pg_catalog.TEXT;
BEGIN
  IF unsafe_search_path IS NULL THEN
    unsafe_search_path := pg_catalog.current_setting('search_path');
  END IF;

  search_path_parts := pg_catalog.string_to_array(unsafe_search_path, ',');
  search_path_parts := (
    SELECT pg_catalog.array_agg(TRIM(schema_name::text))
    FROM pg_catalog.unnest(search_path_parts) AS schema_name
    WHERE TRIM(schema_name::text) OPERATOR(pg_catalog.!~~) 'pg_temp%'
  );
  search_path_parts := (SELECT pg_catalog.array_remove(search_path_parts, 'pg_catalog'));
  search_path_parts := (SELECT pg_catalog.array_append(search_path_parts, 'pg_temp'));
  SELECT pg_catalog.array_to_string(search_path_parts, ',') INTO safe_search_path;
  RETURN safe_search_path;
END;
$$;


--
-- Name: validate_extension(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.validate_extension() RETURNS event_trigger
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$

DECLARE

  schemaname pg_catalog.text;
  extversion pg_catalog.text;
  r pg_catalog.RECORD;

BEGIN
  IF tg_tag OPERATOR(pg_catalog.=) 'CREATE EXTENSION'
       OR tg_tag OPERATOR(pg_catalog.=) 'ALTER EXTENSION' THEN
    PERFORM _heroku.validate_search_path();

    FOR r IN SELECT * FROM pg_catalog.pg_event_trigger_ddl_commands()
    LOOP
      CONTINUE WHEN (r.command_tag OPERATOR(pg_catalog.!=) 'CREATE EXTENSION'
                       AND r.command_tag OPERATOR(pg_catalog.!=) 'ALTER EXTENSION')
                    OR r.object_type OPERATOR(pg_catalog.!=) 'extension';

      SELECT n.nspname, e.extversion
        INTO schemaname, extversion
        FROM pg_catalog.pg_extension AS e
        INNER JOIN pg_catalog.pg_namespace AS n
        ON e.extnamespace OPERATOR(pg_catalog.=) n.oid
        WHERE e.oid OPERATOR(pg_catalog.=) r.objid;

      IF schemaname OPERATOR(pg_catalog.=) '_heroku' THEN
        RAISE EXCEPTION 'Extensions are not allowed in the _heroku schema';
      END IF;

      IF extversion OPERATOR(pg_catalog.=) 'unpackaged' THEN
        RAISE EXCEPTION 'Unable to perform this operation: extension version "unpackaged" is not allowed';
      END IF;
    END LOOP;
  END IF;
END;
$$;


--
-- Name: validate_extension_query(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.validate_extension_query() RETURNS void
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$
DECLARE
  query pg_catalog.text;
BEGIN
    query := pg_catalog.unistr(pg_catalog.lower(pg_catalog.current_query()));
    IF query OPERATOR(pg_catalog.~) '\munpackaged\M' THEN
      RAISE EXCEPTION 'Unable to perform this operation: extension version "unpackaged" is not allowed';
    END IF;
END;
$$;


--
-- Name: validate_pg_temp_clean(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.validate_pg_temp_clean() RETURNS void
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $$
BEGIN
  IF pg_catalog.pg_my_temp_schema() OPERATOR(pg_catalog.!=) 0 AND EXISTS (
    SELECT 1 FROM pg_catalog.pg_class
      WHERE relnamespace OPERATOR(pg_catalog.=) pg_catalog.pg_my_temp_schema()
        AND relkind OPERATOR(pg_catalog.=) ANY(ARRAY['r', 'v', 'm', 'f', 'p', 'S']::"char"[])
    UNION ALL
    SELECT 1 FROM pg_catalog.pg_proc
      WHERE pronamespace OPERATOR(pg_catalog.=) pg_catalog.pg_my_temp_schema()
    UNION ALL
    SELECT 1 FROM pg_catalog.pg_type
      WHERE typnamespace OPERATOR(pg_catalog.=) pg_catalog.pg_my_temp_schema()
    UNION ALL
    SELECT 1 FROM pg_catalog.pg_operator
      WHERE oprnamespace OPERATOR(pg_catalog.=) pg_catalog.pg_my_temp_schema()
  ) THEN
    RAISE EXCEPTION 'Unable to perform this operation with current session state. Reset your session and try again.';
  END IF;
END;
$$;


--
-- Name: validate_reset_search_path(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.validate_reset_search_path() RETURNS void
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog', 'pg_temp'
    AS $_$
DECLARE

  reset_search_path pg_catalog.TEXT;
  entries pg_catalog.TEXT[] := '{}';
  entry pg_catalog.TEXT := '';
  ch pg_catalog.TEXT;
  in_quotes pg_catalog.BOOL := false;
  was_quoted pg_catalog.BOOL := false;
  pos pg_catalog.INT4 := 1;
  len pg_catalog.INT4;
  pg_catalog_index pg_catalog.INT4;
  error_message pg_catalog.TEXT;

BEGIN

  -- Extension install scripts can read the reset value (database/role setting or startup option)
  -- and SET it mid-script, so it must satisfy the same ordering rules as the live session value.
  -- Entries are checked as written, not resolved: "$user" and schema existence depend on the role
  -- running the install script, which is not the role running this check.
  error_message := pg_catalog.format(
    'Unable to perform this operation with the default search_path configuration. '
    'Try: ALTER DATABASE %s RESET search_path (or ALTER ROLE ... RESET search_path, '
    'or remove search_path from connection options), then reconnect.',
    pg_catalog.quote_ident(pg_catalog.current_database())
  );

  SELECT s.reset_val INTO reset_search_path
    FROM pg_catalog.pg_settings AS s
    WHERE s.name OPERATOR(pg_catalog.=) 'search_path';

  -- Split like Postgres' SplitIdentifierString: comma separated, double quotes with "" escapes,
  -- unquoted names downcased, surrounding whitespace ignored.
  len := pg_catalog.length(reset_search_path);
  WHILE pos OPERATOR(pg_catalog.<=) len LOOP
    ch := pg_catalog.substr(reset_search_path, pos, 1);
    IF in_quotes THEN
      IF ch OPERATOR(pg_catalog.=) '"' THEN
        IF pg_catalog.substr(reset_search_path, pos OPERATOR(pg_catalog.+) 1, 1) OPERATOR(pg_catalog.=) '"' THEN
          entry := entry OPERATOR(pg_catalog.||) '"';
          pos := pos OPERATOR(pg_catalog.+) 1;
        ELSE
          in_quotes := false;
        END IF;
      ELSE
        entry := entry OPERATOR(pg_catalog.||) ch;
      END IF;
    ELSIF ch OPERATOR(pg_catalog.=) '"' THEN
      in_quotes := true;
      was_quoted := true;
    ELSIF ch OPERATOR(pg_catalog.=) ',' THEN
      entries := pg_catalog.array_append(entries, entry);
      entry := '';
      was_quoted := false;
    ELSIF ch OPERATOR(pg_catalog.!~) '\s' THEN
      entry := entry OPERATOR(pg_catalog.||) (CASE WHEN was_quoted THEN ch ELSE pg_catalog.lower(ch) END);
    END IF;
    pos := pos OPERATOR(pg_catalog.+) 1;
  END LOOP;

  IF in_quotes THEN
    RAISE EXCEPTION '%', error_message;
  END IF;
  IF len OPERATOR(pg_catalog.>) 0 THEN
    entries := pg_catalog.array_append(entries, entry);
  END IF;

  IF entries[1] OPERATOR(pg_catalog.~~) 'pg_temp%' THEN
    RAISE EXCEPTION '%', error_message;
  END IF;

  pg_catalog_index := pg_catalog.array_position(entries, 'pg_catalog');
  IF pg_catalog_index IS NOT NULL AND pg_catalog_index OPERATOR(pg_catalog.!=) 1 THEN
    RAISE EXCEPTION '%', error_message;
  END IF;
END;
$_$;


--
-- Name: validate_search_path(); Type: FUNCTION; Schema: _heroku; Owner: -
--

CREATE FUNCTION _heroku.validate_search_path() RETURNS void
    LANGUAGE plpgsql
    AS $$
DECLARE

  current_search_path pg_catalog.TEXT;
  safe_search_path pg_catalog.TEXT;
  current_schemas pg_catalog.TEXT[];
  pg_catalog_index pg_catalog.INT4;

BEGIN

  current_search_path := pg_catalog.current_setting('search_path');
  current_schemas := (SELECT pg_catalog.current_schemas(true));
  safe_search_path := _heroku.sanitize_search_path(current_search_path);

  IF current_schemas[1] OPERATOR(pg_catalog.~~) 'pg_temp%' THEN
    RAISE EXCEPTION 'Unable to perform this operation with current schema configuration. Try: SET search_path TO %.', safe_search_path;
  END IF;

  IF ('pg_catalog' OPERATOR(pg_catalog.=) ANY(current_schemas)) THEN
    SELECT pg_catalog.array_position(current_schemas, 'pg_catalog') INTO pg_catalog_index;
    IF pg_catalog_index OPERATOR(pg_catalog.!=) 1 THEN
      RAISE EXCEPTION 'Unable to perform this operation with current schema configuration. Try: SET search_path TO %.', safe_search_path;
    END IF;
  END IF;
END;
$$;


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: appeals; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.appeals (
    id integer NOT NULL,
    guild_id bigint NOT NULL,
    case_id integer NOT NULL,
    user_id bigint NOT NULL,
    reason text NOT NULL,
    status text DEFAULT 'pending'::text,
    reviewed_by bigint,
    review_reason text,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: appeals_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.appeals_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: appeals_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.appeals_id_seq OWNED BY public.appeals.id;


--
-- Name: bet_coupon_claims; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_coupon_claims (
    id bigint NOT NULL,
    code text NOT NULL,
    guild_id bigint NOT NULL,
    user_id bigint NOT NULL,
    amount bigint NOT NULL,
    claimed_at timestamp without time zone DEFAULT now() NOT NULL
);


--
-- Name: bet_coupon_claims_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.bet_coupon_claims_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: bet_coupon_claims_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.bet_coupon_claims_id_seq OWNED BY public.bet_coupon_claims.id;


--
-- Name: bet_coupons; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_coupons (
    code text NOT NULL,
    amount bigint NOT NULL,
    max_uses integer DEFAULT 1 NOT NULL,
    uses integer DEFAULT 0 NOT NULL,
    expires_at timestamp without time zone,
    created_by bigint NOT NULL,
    created_at timestamp without time zone DEFAULT now() NOT NULL,
    is_active smallint DEFAULT 1 NOT NULL
);


--
-- Name: bet_role_bonus_claims; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_role_bonus_claims (
    guild_id bigint NOT NULL,
    user_id bigint NOT NULL,
    role_id bigint NOT NULL,
    last_claimed_at timestamp without time zone NOT NULL
);


--
-- Name: bet_role_bonuses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_role_bonuses (
    guild_id bigint NOT NULL,
    role_id bigint NOT NULL,
    role_name text,
    amount bigint NOT NULL,
    frequency text DEFAULT 'weekly'::text NOT NULL,
    created_at timestamp without time zone DEFAULT now() NOT NULL
);


--
-- Name: bet_wallets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_wallets (
    guild_id bigint NOT NULL,
    user_id bigint NOT NULL,
    balance bigint DEFAULT 10000 NOT NULL,
    total_bets integer DEFAULT 0 NOT NULL,
    wins integer DEFAULT 0 NOT NULL,
    losses integer DEFAULT 0 NOT NULL,
    voids integer DEFAULT 0 NOT NULL,
    total_wagered bigint DEFAULT 0 NOT NULL,
    total_payout bigint DEFAULT 0 NOT NULL,
    max_win bigint DEFAULT 0 NOT NULL,
    created_at timestamp without time zone DEFAULT now() NOT NULL,
    last_bet_at timestamp without time zone
);


--
-- Name: bet_weekly_resets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bet_weekly_resets (
    guild_id bigint NOT NULL,
    last_reset_at timestamp without time zone NOT NULL
);


--
-- Name: cases; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.cases (
    id integer NOT NULL,
    guild_id bigint NOT NULL,
    case_type text NOT NULL,
    user_id bigint NOT NULL,
    moderator_id bigint NOT NULL,
    reason text,
    extra json,
    is_active boolean DEFAULT true,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: cases_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.cases_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: cases_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.cases_id_seq OWNED BY public.cases.id;


--
-- Name: channel_configs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.channel_configs (
    channel_id bigint NOT NULL,
    enabled boolean DEFAULT true,
    limits text DEFAULT '{}'::text,
    disabled_commands text DEFAULT '[]'::text,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: command_usage; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.command_usage (
    id integer NOT NULL,
    channel_id bigint,
    command_type text,
    command_name text,
    user_id bigint,
    used_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: command_usage_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.command_usage_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: command_usage_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.command_usage_id_seq OWNED BY public.command_usage.id;


--
-- Name: dyno_commands; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.dyno_commands (
    id integer NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    command text NOT NULL,
    command_type text NOT NULL,
    channel_id bigint NOT NULL,
    channel_name text NOT NULL,
    message_id bigint,
    "timestamp" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    reported boolean DEFAULT false,
    report_message_id bigint,
    report_channel_id bigint,
    target_user text,
    reason text,
    evidence_url text
);


--
-- Name: dyno_commands_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.dyno_commands_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: dyno_commands_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.dyno_commands_id_seq OWNED BY public.dyno_commands.id;


--
-- Name: football_bets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.football_bets (
    id bigint NOT NULL,
    guild_id bigint NOT NULL,
    user_id bigint NOT NULL,
    fixture_id bigint NOT NULL,
    league_id bigint,
    league_name text,
    home_team text NOT NULL,
    away_team text NOT NULL,
    kickoff_at timestamp without time zone,
    pick text NOT NULL,
    amount bigint NOT NULL,
    odds double precision DEFAULT 1.5 NOT NULL,
    multiplier double precision DEFAULT 1.5 NOT NULL,
    status text DEFAULT 'open'::text NOT NULL,
    payout bigint DEFAULT 0 NOT NULL,
    result_pick text,
    settle_note text,
    created_at timestamp without time zone DEFAULT now() NOT NULL,
    settled_at timestamp without time zone
);


--
-- Name: football_bets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.football_bets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: football_bets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.football_bets_id_seq OWNED BY public.football_bets.id;


--
-- Name: football_fixtures_scraped; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.football_fixtures_scraped (
    fixture_id bigint NOT NULL,
    league_key text NOT NULL,
    league_name text,
    home_team text NOT NULL,
    away_team text NOT NULL,
    kickoff_at timestamp without time zone,
    home_goals integer,
    away_goals integer,
    result_pick text,
    status text DEFAULT 'scheduled'::text,
    onefoot_url text,
    flashscore_url text,
    last_updated timestamp without time zone DEFAULT now(),
    created_at timestamp without time zone DEFAULT now()
);


--
-- Name: guild_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.guild_config (
    guild_id bigint NOT NULL,
    log_channel_id bigint,
    mod_role_id bigint,
    dm_notify boolean DEFAULT true,
    auto_delete boolean DEFAULT false,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    banned_role_id bigint,
    appeal_channel_id bigint,
    mod_role_ids json
);


--
-- Name: hug_stats; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.hug_stats (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    total_hugs integer DEFAULT 0
);


--
-- Name: interaction_blocks; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.interaction_blocks (
    guild_id bigint NOT NULL,
    owner_user_id bigint NOT NULL,
    blocked_user_id bigint NOT NULL,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: kiss_recoveries; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.kiss_recoveries (
    pair_key text NOT NULL,
    recovery_month text NOT NULL,
    uses_used integer DEFAULT 0
);


--
-- Name: kiss_stats; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.kiss_stats (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    total_kisses integer DEFAULT 0,
    current_streak integer DEFAULT 0,
    last_kiss_date date,
    last_channel_id bigint
);


--
-- Name: marriage_recoveries; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.marriage_recoveries (
    pair_key text NOT NULL,
    recovery_month text NOT NULL,
    uses_used integer DEFAULT 0
);


--
-- Name: marriage_state; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.marriage_state (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    marriage_unlocked boolean DEFAULT false,
    unlocked_at text,
    married_at text,
    married_by bigint,
    divorced_at text,
    love_phrase text
);


--
-- Name: prebans; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.prebans (
    user_id bigint NOT NULL,
    guild_id bigint NOT NULL,
    case_id integer NOT NULL,
    reason text NOT NULL,
    moderator_id bigint NOT NULL,
    has_appealed boolean DEFAULT false,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    expires_at timestamp without time zone NOT NULL
);


--
-- Name: report_logs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.report_logs (
    id integer NOT NULL,
    report_id integer,
    staff_id bigint,
    staff_name text,
    action_type text,
    reason text,
    "timestamp" text
);


--
-- Name: report_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.report_logs_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: report_logs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.report_logs_id_seq OWNED BY public.report_logs.id;


--
-- Name: spotify_oauth_state; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.spotify_oauth_state (
    state text NOT NULL,
    user_id bigint NOT NULL,
    expires_at bigint NOT NULL,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: spotify_tokens; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.spotify_tokens (
    user_id bigint NOT NULL,
    access_token text NOT NULL,
    refresh_token text NOT NULL,
    scope text,
    expires_at bigint NOT NULL,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: spotify_whitelist; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.spotify_whitelist (
    user_id bigint NOT NULL,
    added_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: staff_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.staff_config (
    key text NOT NULL,
    value text NOT NULL,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: staff_metrics; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.staff_metrics (
    id integer NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    date date NOT NULL,
    messages_sent integer DEFAULT 0,
    commands_used integer DEFAULT 0,
    warns_issued integer DEFAULT 0,
    mutes_issued integer DEFAULT 0,
    bans_issued integer DEFAULT 0,
    kicks_issued integer DEFAULT 0,
    timeouts_issued integer DEFAULT 0,
    other_commands integer DEFAULT 0,
    tickets_handled integer DEFAULT 0,
    tickets_participated integer DEFAULT 0,
    reports_made integer DEFAULT 0,
    voice_time integer DEFAULT 0,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: staff_metrics_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.staff_metrics_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: staff_metrics_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.staff_metrics_id_seq OWNED BY public.staff_metrics.id;


--
-- Name: staff_reports; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.staff_reports (
    id integer NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    command_id integer NOT NULL,
    report_type text NOT NULL,
    target_user text,
    reason text NOT NULL,
    evidence_url text,
    report_message_id bigint,
    report_channel_id bigint,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);


--
-- Name: staff_reports_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.staff_reports_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: staff_reports_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.staff_reports_id_seq OWNED BY public.staff_reports.id;


--
-- Name: suggestion_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.suggestion_config (
    guild_id bigint NOT NULL,
    channel_id bigint NOT NULL
);


--
-- Name: ticket_activity_logs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ticket_activity_logs (
    id integer NOT NULL,
    ticket_id integer,
    staff_id bigint,
    staff_name text,
    activity_type text,
    description text,
    "timestamp" text
);


--
-- Name: ticket_activity_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ticket_activity_logs_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ticket_activity_logs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ticket_activity_logs_id_seq OWNED BY public.ticket_activity_logs.id;


--
-- Name: ticket_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ticket_config (
    guild_id bigint NOT NULL,
    log_channel_id bigint
);


--
-- Name: ticket_panel_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ticket_panel_config (
    guild_id bigint NOT NULL,
    panel_id text NOT NULL,
    category_id bigint,
    role_ids text,
    channel_name text
);


--
-- Name: ticket_panels; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ticket_panels (
    id text NOT NULL,
    guild_id bigint NOT NULL,
    name text NOT NULL,
    description text,
    emoji text,
    button_style text,
    category_id bigint NOT NULL,
    welcome_title text,
    welcome_message text,
    welcome_image text
);


--
-- Name: tickets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.tickets (
    id integer NOT NULL,
    ticket_id bigint NOT NULL,
    channel_id bigint NOT NULL,
    channel_name text NOT NULL,
    creator_id bigint NOT NULL,
    creator_name text NOT NULL,
    first_responder_id bigint,
    first_responder_name text,
    participants text,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    closed_at timestamp without time zone,
    status text DEFAULT 'open'::text,
    category text,
    messages_count integer DEFAULT 0
);


--
-- Name: tickets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.tickets_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: tickets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.tickets_id_seq OWNED BY public.tickets.id;


--
-- Name: welcome_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.welcome_config (
    guild_id bigint NOT NULL,
    message text DEFAULT 'Welcome to the server! {user}'::text NOT NULL,
    background_url text,
    enabled boolean DEFAULT true,
    channel_id bigint,
    background_data text
);


--
-- Name: appeals id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.appeals ALTER COLUMN id SET DEFAULT nextval('public.appeals_id_seq'::regclass);


--
-- Name: bet_coupon_claims id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_coupon_claims ALTER COLUMN id SET DEFAULT nextval('public.bet_coupon_claims_id_seq'::regclass);


--
-- Name: cases id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cases ALTER COLUMN id SET DEFAULT nextval('public.cases_id_seq'::regclass);


--
-- Name: command_usage id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.command_usage ALTER COLUMN id SET DEFAULT nextval('public.command_usage_id_seq'::regclass);


--
-- Name: dyno_commands id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.dyno_commands ALTER COLUMN id SET DEFAULT nextval('public.dyno_commands_id_seq'::regclass);


--
-- Name: football_bets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.football_bets ALTER COLUMN id SET DEFAULT nextval('public.football_bets_id_seq'::regclass);


--
-- Name: report_logs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.report_logs ALTER COLUMN id SET DEFAULT nextval('public.report_logs_id_seq'::regclass);


--
-- Name: staff_metrics id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.staff_metrics ALTER COLUMN id SET DEFAULT nextval('public.staff_metrics_id_seq'::regclass);


--
-- Name: staff_reports id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.staff_reports ALTER COLUMN id SET DEFAULT nextval('public.staff_reports_id_seq'::regclass);


--
-- Name: ticket_activity_logs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_activity_logs ALTER COLUMN id SET DEFAULT nextval('public.ticket_activity_logs_id_seq'::regclass);


--
-- Name: tickets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.tickets ALTER COLUMN id SET DEFAULT nextval('public.tickets_id_seq'::regclass);


--
-- Name: appeals appeals_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.appeals
    ADD CONSTRAINT appeals_pkey PRIMARY KEY (id);


--
-- Name: bet_coupon_claims bet_coupon_claims_code_guild_id_user_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_coupon_claims
    ADD CONSTRAINT bet_coupon_claims_code_guild_id_user_id_key UNIQUE (code, guild_id, user_id);


--
-- Name: bet_coupon_claims bet_coupon_claims_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_coupon_claims
    ADD CONSTRAINT bet_coupon_claims_pkey PRIMARY KEY (id);


--
-- Name: bet_coupons bet_coupons_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_coupons
    ADD CONSTRAINT bet_coupons_pkey PRIMARY KEY (code);


--
-- Name: bet_role_bonus_claims bet_role_bonus_claims_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_role_bonus_claims
    ADD CONSTRAINT bet_role_bonus_claims_pkey PRIMARY KEY (guild_id, user_id, role_id);


--
-- Name: bet_role_bonuses bet_role_bonuses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_role_bonuses
    ADD CONSTRAINT bet_role_bonuses_pkey PRIMARY KEY (guild_id, role_id);


--
-- Name: bet_wallets bet_wallets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_wallets
    ADD CONSTRAINT bet_wallets_pkey PRIMARY KEY (guild_id, user_id);


--
-- Name: bet_weekly_resets bet_weekly_resets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bet_weekly_resets
    ADD CONSTRAINT bet_weekly_resets_pkey PRIMARY KEY (guild_id);


--
-- Name: cases cases_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cases
    ADD CONSTRAINT cases_pkey PRIMARY KEY (id);


--
-- Name: channel_configs channel_configs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.channel_configs
    ADD CONSTRAINT channel_configs_pkey PRIMARY KEY (channel_id);


--
-- Name: command_usage command_usage_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.command_usage
    ADD CONSTRAINT command_usage_pkey PRIMARY KEY (id);


--
-- Name: dyno_commands dyno_commands_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.dyno_commands
    ADD CONSTRAINT dyno_commands_pkey PRIMARY KEY (id);


--
-- Name: football_bets football_bets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.football_bets
    ADD CONSTRAINT football_bets_pkey PRIMARY KEY (id);


--
-- Name: football_fixtures_scraped football_fixtures_scraped_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.football_fixtures_scraped
    ADD CONSTRAINT football_fixtures_scraped_pkey PRIMARY KEY (fixture_id);


--
-- Name: guild_config guild_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.guild_config
    ADD CONSTRAINT guild_config_pkey PRIMARY KEY (guild_id);


--
-- Name: hug_stats hug_stats_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.hug_stats
    ADD CONSTRAINT hug_stats_pkey PRIMARY KEY (pair_key);


--
-- Name: interaction_blocks interaction_blocks_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.interaction_blocks
    ADD CONSTRAINT interaction_blocks_pkey PRIMARY KEY (guild_id, owner_user_id, blocked_user_id);


--
-- Name: kiss_recoveries kiss_recoveries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.kiss_recoveries
    ADD CONSTRAINT kiss_recoveries_pkey PRIMARY KEY (pair_key);


--
-- Name: kiss_stats kiss_stats_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.kiss_stats
    ADD CONSTRAINT kiss_stats_pkey PRIMARY KEY (pair_key);


--
-- Name: marriage_recoveries marriage_recoveries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.marriage_recoveries
    ADD CONSTRAINT marriage_recoveries_pkey PRIMARY KEY (pair_key);


--
-- Name: marriage_state marriage_state_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.marriage_state
    ADD CONSTRAINT marriage_state_pkey PRIMARY KEY (pair_key);


--
-- Name: prebans prebans_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.prebans
    ADD CONSTRAINT prebans_pkey PRIMARY KEY (user_id);


--
-- Name: report_logs report_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.report_logs
    ADD CONSTRAINT report_logs_pkey PRIMARY KEY (id);


--
-- Name: spotify_oauth_state spotify_oauth_state_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.spotify_oauth_state
    ADD CONSTRAINT spotify_oauth_state_pkey PRIMARY KEY (state);


--
-- Name: spotify_tokens spotify_tokens_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.spotify_tokens
    ADD CONSTRAINT spotify_tokens_pkey PRIMARY KEY (user_id);


--
-- Name: spotify_whitelist spotify_whitelist_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.spotify_whitelist
    ADD CONSTRAINT spotify_whitelist_pkey PRIMARY KEY (user_id);


--
-- Name: staff_config staff_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.staff_config
    ADD CONSTRAINT staff_config_pkey PRIMARY KEY (key);


--
-- Name: staff_metrics staff_metrics_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.staff_metrics
    ADD CONSTRAINT staff_metrics_pkey PRIMARY KEY (id);


--
-- Name: staff_reports staff_reports_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.staff_reports
    ADD CONSTRAINT staff_reports_pkey PRIMARY KEY (id);


--
-- Name: suggestion_config suggestion_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.suggestion_config
    ADD CONSTRAINT suggestion_config_pkey PRIMARY KEY (guild_id);


--
-- Name: ticket_activity_logs ticket_activity_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_activity_logs
    ADD CONSTRAINT ticket_activity_logs_pkey PRIMARY KEY (id);


--
-- Name: ticket_config ticket_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_config
    ADD CONSTRAINT ticket_config_pkey PRIMARY KEY (guild_id);


--
-- Name: ticket_panel_config ticket_panel_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_panel_config
    ADD CONSTRAINT ticket_panel_config_pkey PRIMARY KEY (guild_id, panel_id);


--
-- Name: ticket_panels ticket_panels_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_panels
    ADD CONSTRAINT ticket_panels_pkey PRIMARY KEY (id);


--
-- Name: tickets tickets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.tickets
    ADD CONSTRAINT tickets_pkey PRIMARY KEY (id);


--
-- Name: tickets tickets_ticket_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.tickets
    ADD CONSTRAINT tickets_ticket_id_key UNIQUE (ticket_id);


--
-- Name: welcome_config welcome_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.welcome_config
    ADD CONSTRAINT welcome_config_pkey PRIMARY KEY (guild_id);


--
-- Name: idx_appeals_pending; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_appeals_pending ON public.appeals USING btree (guild_id, status);


--
-- Name: idx_cases_guild_user; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_cases_guild_user ON public.cases USING btree (guild_id, user_id);


--
-- Name: idx_dyno_commands_reported; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_dyno_commands_reported ON public.dyno_commands USING btree (reported, user_id);


--
-- Name: idx_dyno_commands_user; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_dyno_commands_user ON public.dyno_commands USING btree (user_id, "timestamp");


--
-- Name: idx_interaction_blocks_target; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_interaction_blocks_target ON public.interaction_blocks USING btree (guild_id, blocked_user_id);


--
-- Name: idx_prebans_expires; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_prebans_expires ON public.prebans USING btree (expires_at);


--
-- Name: idx_staff_metrics_user_date; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_staff_metrics_user_date ON public.staff_metrics USING btree (user_id, date);


--
-- Name: idx_staff_reports_command; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_staff_reports_command ON public.staff_reports USING btree (command_id);


--
-- Name: idx_staff_reports_user; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_staff_reports_user ON public.staff_reports USING btree (user_id, created_at);


--
-- Name: idx_tickets_responder; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_tickets_responder ON public.tickets USING btree (first_responder_id);


--
-- Name: ix_bets_open_fixture; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_bets_open_fixture ON public.football_bets USING btree (guild_id, fixture_id, status);


--
-- Name: ix_bets_user; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_bets_user ON public.football_bets USING btree (guild_id, user_id, created_at);


--
-- Name: ix_coupon_claims_user; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_coupon_claims_user ON public.bet_coupon_claims USING btree (guild_id, user_id);


--
-- Name: ix_fixtures_date; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_fixtures_date ON public.football_fixtures_scraped USING btree (kickoff_at);


--
-- Name: ix_fixtures_league; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_fixtures_league ON public.football_fixtures_scraped USING btree (league_key, status);


--
-- Name: ix_role_claims; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_role_claims ON public.bet_role_bonus_claims USING btree (guild_id, role_id);


--
-- Name: ux_open_bet_per_user; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX ux_open_bet_per_user ON public.football_bets USING btree (guild_id, user_id, fixture_id) WHERE (status = 'open'::text);


--
-- Name: 00_validate_before_start; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER "00_validate_before_start" ON ddl_command_start
   EXECUTE FUNCTION _heroku.extension_before_run();


--
-- Name: 00_validate_extension_after; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER "00_validate_extension_after" ON ddl_command_end
   EXECUTE FUNCTION _heroku.validate_extension();


--
-- Name: 01_configure_extension_after; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER "01_configure_extension_after" ON ddl_command_end
   EXECUTE FUNCTION _heroku.create_ext();


--
-- Name: 01_configure_extension_drop; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER "01_configure_extension_drop" ON sql_drop
   EXECUTE FUNCTION _heroku.drop_ext();


--
-- Name: 01_extension_before_drop; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER "01_extension_before_drop" ON ddl_command_start
   EXECUTE FUNCTION _heroku.extension_before_drop();


--
-- PostgreSQL database dump complete
--

\unrestrict 15V0JeCPOrfZmSeYu1RInL40bb0j0Ob3Ps3P6dunp7GIYgzhm8IrwzkNQRhhf4W

